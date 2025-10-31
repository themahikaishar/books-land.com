use super::schemas::CategoryCreatePayload;
use crate::database::{Connection, Id};
use crate::errors::{Error, Result};

pub async fn create_category(
    connection: &Connection,
    payload: CategoryCreatePayload,
) -> Result<Id> {
    let id = sqlx::query(
        r#"
          INSERT INTO `categories`
          (`name`)
          VALUES (?)
        "#,
    )
    .bind(&payload.name)
    .execute(connection)
    .await
    .map_err(|_| Error::FailToCreate {
        name: "category".to_string(),
    })?
    .last_insert_id();

    Ok(id as Id)
}
