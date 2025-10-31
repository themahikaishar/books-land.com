use super::schemas::SignupPayload;
use crate::database::{Connection, Id};
use crate::errors::{Error, Result};

pub async fn create_user(connection: &Connection, payload: SignupPayload) -> Result<Id> {
    // TODO: hashed password

    let id = sqlx::query(
        r#"
            INSERT INTO `users`
            (`name`, `email`, `pass`)
            VALUES (?,  ?, ?)
        "#,
    )
    .bind(payload.name)
    .bind(payload.email)
    .bind(payload.pass)
    .execute(connection)
    .await
    .map_err(|_| Error::FailToCreate {
        name: "user".to_string(),
    })?
    .last_insert_id();

    Ok(id as Id)
}

pub async fn logout(_connection: &Connection, _user_id: Id) -> Result<()> {
    // TODO: remove from database
    Ok(())
}
