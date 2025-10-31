use super::schemas::ReviewCreatePayload;
use crate::database;
use crate::errors::Result;
use crate::middlewares::AuthContext;
use axum::
    Json
;
use serde_json::{json, Value};

pub async fn create_review_handler(
    auth_context: AuthContext,
    Json(payload): Json<ReviewCreatePayload>,
) -> Result<Json<Value>> {
    let connection = database::connection().await?;

    let review_id =
        super::services::create_review(&connection, payload, auth_context.user_id()).await?;

    let body = json!({
        "result": {
            "success": true,
            "id": review_id
        }
    });

    Ok(Json(body))
}

pub async fn get_reviews_handler() -> Result<Json<Value>> {
    let connection = database::connection().await?;

    let reviews = super::services::get_reviews(&connection).await?;

    let body = json!({
        "reuslt": {
            "success": true,
            "reviews": reviews
        }
    });

    Ok(Json(body))
}
