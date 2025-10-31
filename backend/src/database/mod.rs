use sqlx::{Pool, mysql::{ MySql, MySqlPoolOptions}};
use crate::errors::{Result, Error};

pub type Connection = Pool<MySql>;

pub type Id = i64;
pub type Integer = i32;
pub type Text = String;
pub type Date = String;

pub async fn connection() -> Result<Connection> {
  MySqlPoolOptions::new()
    .max_connections(5)
    .connect("mysql://root:2024@localhost/books-land")
    .await
    .map_err(|_| Error::DatabaseFailToConnect)
}

pub async fn inti_database() -> Result<()> {
  Ok(())
}
