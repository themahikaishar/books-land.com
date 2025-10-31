use super::schemas::{GetOrderByIdParams, OrderCreatePayload};
use crate::database;
use crate::errors::Result;
use crate::middlewares::AuthContext;
use axum::{extract::Path, Json};
use serde_json::{json, Value};

pub async fn create_order_handler(
    auth_context: AuthContext,
    Json(payload): Json<OrderCreatePayload>,
) -> Result<Json<Value>> {
    let connection = database::connection().await?;

    let order_id =
        super::services::create_order(&connection, payload, auth_context.user_id()).await?;

    let body = json!({
        "result": {
            "success": true,
            "id": order_id
        }
    });

    Ok(Json(body))
}

pub async fn get_order_handler(
    Path(order_params): Path<GetOrderByIdParams>,
) -> Result<Json<Value>> {
    let connection = database::connection().await?;

    let order = super::services::get_order(&connection, order_params.order_id).await?;

    let body = json!({
        "result": {
            "success": true,
            "order": order
        }
    });

    Ok(Json(body))
}

pub async fn get_orders_handler() -> Result<Json<Value>> {
    let connection = database::connection().await?;

    let orders = super::services::get_orders(&connection).await?;

    let body = json!({
        "reuslt": {
            "success": true,
            "orders": orders
        }
    });

    Ok(Json(body))
}
