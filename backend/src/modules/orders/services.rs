use super::schemas::{OrderReply, OrderCreatePayload};
use crate::database::{Connection, Id};
use crate::errors::{Error, Result};

pub async fn create_order(
    connection: &Connection,
    payload: OrderCreatePayload,
    user_id: Id,
) -> Result<Id> {
    let id = sqlx::query(
        r#"
          INSERT INTO `orders`
          (`state`, `address`, `book_id`, `user_id`)
          VALUES (?,  ?, ?, ?)
        "#,
    )
    .bind(1)
    .bind(&payload.address)
    .bind(payload.book_id)
    .bind(user_id)
    .execute(connection)
    .await
    .map_err(|_| Error::FailToCreate {
        name: "order".to_string(),
    })?
    .last_insert_id();

    Ok(id as Id)
}

pub async fn get_order(connection: &Connection, order_id: Id) -> Result<OrderReply> {
    sqlx::query_as::<_, OrderReply>(
        r#"
        SELECT
            `orders`.*, 
            `users`.`name` as `user_name`,
            `users`.`img` as `user_img`,
            `books`.`name` as `book_name`,
            `books`.`img` as `book_img`
        FROM `orders`
        LEFT JOIN `users`
            ON `users`.`id` = `orders`.`user_id`
        LEFT JOIN `books`
            ON `books`.`id` = `orders`.`book_id`
        WHERE `orders`.`id` = ?
        "#,
    )
    .bind(order_id)
    .fetch_one(connection)
    .await
    .map_err(|_| Error::FaileToFetch {
        name: "order".to_string(),
    })
}

pub async fn get_orders(connection: &Connection) -> Result<Vec<OrderReply>> {
    // TODO: InfinityScrollQuery { skip, last_id }

    sqlx::query_as::<_, OrderReply>(
        r#"
        SELECT
            `orders`.*, 
            `users`.`name` as `user_name`,
            `users`.`img` as `user_img`,
            `books`.`name` as `book_name`,
            `books`.`img` as `book_img`
        FROM `orders`
        LEFT JOIN `users`
            ON `users`.`id` = `orders`.`user_id`
        LEFT JOIN `books`
            ON `books`.`id` = `orders`.`book_id`
        "#,
    )
    // .bind(skip)
    .fetch_all(connection)
    .await
    .map_err(|_| Error::FailToFetchAll {
        name: "order".to_string(),
    })
}
