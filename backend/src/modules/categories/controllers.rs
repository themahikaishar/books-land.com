use super::schemas::CategoryCreatePayload;
use crate::database;
use crate::errors::Result;
use axum::Json;
use serde_json::{json, Value};

pub async fn create_category_handler(
    // auth_context: AuthContext,
    Json(payload): Json<CategoryCreatePayload>,
) -> Result<Json<Value>> {
    let connection = database::connection().await?;

    let category_id = super::services::create_category(&connection, payload).await?;

    let body = json!({
        "result": {
            "success": true,
            "id": category_id
        }
    });

    Ok(Json(body))
}
