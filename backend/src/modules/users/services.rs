use super::schemas::User;
use crate::database::{Connection, Id};
use crate::errors::{Error, Result};

pub async fn get_user(connection: &Connection, user_id: Id) -> Result<User> {
    sqlx::query_as::<_, User>(
        r#"
            SELECT `users`.* FROM `users`
            WHERE `users`.`id` = ?
        "#,
    )
    .bind(user_id)
    .fetch_one(connection)
    .await
    .map_err(|_| Error::NotFound {
        name: "get_user".to_string(),
        id: user_id,
    })
}

pub async fn get_user_by_email(connection: &Connection, email: &str) -> Result<User> {
    sqlx::query_as::<_, User>(
        r#"
            SELECT `users`.* from `users`
            WHERE `users`.`email` = ?
        "#,
    )
    .bind(email)
    .fetch_one(connection)
    .await
    .map_err(|_| Error::NotFound {
        name: "user".to_string(),
        id: 0,
    })
}
