use super::schemas::{BookCategoriesCreatePayload};
use crate::database::{Connection, Id};
use crate::errors::{Error, Result};

pub async fn create_book_categories(
    connection: &Connection,
    payload: BookCategoriesCreatePayload,
) -> Result<Id> {
    let id = sqlx::query(
        r#"
          INSERT INTO `book_categoriess`
          (`category_id`, `book_id`)
          VALUES (?,  ?)
        "#,
    )
    .bind(payload.category_id)
    .bind(payload.book_id)
    .execute(connection)
    .await
    .map_err(|_| Error::FailToCreate {
        name: "book_categories".to_string(),
    })?
    .last_insert_id();

    Ok(id as Id)
}
