use super::schemas::GetUserByIdParams;
use crate::database;
use crate::errors::Result;
use axum::{extract::Path, Json};
use serde_json::{json, Value};

pub async fn get_user_handler(Path(user_params): Path<GetUserByIdParams>) -> Result<Json<Value>> {
    let connection = database::connection().await?;

    let user = super::services::get_user(&connection, user_params.user_id).await?;

    let body = json!({
        "result": {
            "success": true,
            "user": user
        }
    });

    Ok(Json(body))
}
