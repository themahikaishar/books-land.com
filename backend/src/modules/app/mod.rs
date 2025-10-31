use crate::database::Id;
use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Reply<T> {
  pub success: bool,
  pub data: T,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateReply {
  pub id: Id
}