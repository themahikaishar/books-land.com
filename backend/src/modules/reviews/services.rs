use super::schemas::{ReviewReply, ReviewCreatePayload};
use crate::database::{Connection, Id};
use crate::errors::{Error, Result};

pub async fn create_review(
    connection: &Connection,
    payload: ReviewCreatePayload,
    user_id: Id,
) -> Result<Id> {
    let id = sqlx::query(
        r#"
          INSERT INTO `reviews`
          (`text`, `rating`, `book_id`, `user_id`)
          VALUES (?,  ?, ?, ?)
        "#,
    )
    .bind(&payload.text)
    .bind(payload.rating)
    .bind(payload.book_id)
    .bind(user_id)
    .execute(connection)
    .await
    .map_err(|_| Error::FailToCreate {
        name: "review".to_string(),
    })?
    .last_insert_id();

    Ok(id as Id)
}

pub async fn get_reviews(connection: &Connection) -> Result<Vec<ReviewReply>> {
    // TODO: InfinityScrollQuery { skip, last_id }

    sqlx::query_as::<_, ReviewReply>(
        r#"
        SELECT
            `reviews`.*, 
            `users`.`name` as `user_name`,
            `users`.`img` as `user_img`
        FROM `reviews`
        LEFT JOIN `users`
            ON `users`.`id` = `reviews`.`user_id`
        "#,
    )
    // .bind(skip)
    .fetch_all(connection)
    .await
    .map_err(|_| Error::FailToFetchAll {
        name: "review".to_string(),
    })
}
