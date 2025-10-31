use super::schemas::{BookReply, BookCreatePayload};
use crate::database::{Connection, Id};
use crate::errors::{Error, Result};

pub async fn create_book(
    connection: &Connection,
    payload: BookCreatePayload,
    user_id: Id,
) -> Result<Id> {
    let id = sqlx::query(
        r#"
          INSERT INTO `books`
          (`name`, `des`, `img`, `user_id`)
          VALUES (?,  ?, ?, ?)
        "#,
    )
    .bind(&payload.name)
    .bind(&payload.des)
    .bind(&payload.img)
    .bind(user_id)
    .execute(connection)
    .await
    .map_err(|_| Error::FailToCreate {
        name: "book".to_string(),
    })?
    .last_insert_id();

    Ok(id as Id)
}

pub async fn get_book(connection: &Connection, book_id: Id) -> Result<BookReply> {
    sqlx::query_as::<_, BookReply>(
        r#"
            SELECT
              `books`.*, 
              `users`.`name` as `user_name`,
              `users`.`img` as `user_img`
            FROM `books`
            LEFT JOIN `users`
              ON `users`.`id` = `books`.`user_id`
            WHERE `books`.`id` = ?
        "#,
    )
    .bind(book_id)
    .fetch_one(connection)
    .await
    .map_err(|_| Error::FaileToFetch {
        name: "book".to_string(),
    })
}

pub async fn get_books(connection: &Connection) -> Result<Vec<BookReply>> {
    // TODO: InfinityScrollQuery { skip, last_id }

    sqlx::query_as::<_, BookReply>(
        r#"
            SELECT
              `books`.*, 
              `users`.`name` as `user_name`,
              `users`.`img` as `user_img`
            FROM `books`
            LEFT JOIN `users`
              ON `users`.`id` = `books`.`user_id`
        "#,
    )
    // .bind(skip)
    .fetch_all(connection)
    .await
    .map_err(|_| Error::FailToFetchAll {
        name: "book".to_string(),
    })
}
