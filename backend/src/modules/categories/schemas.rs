use crate::database::Id;
use serde::{Serialize, Deserialize};

#[derive(Debug, Deserialize)]
pub struct CategoryCreatePayload {
    pub name: String,
}

#[derive(Debug, sqlx::FromRow, Serialize)]
pub struct Category {
    pub id: Id,
    pub name: String,
    // pub created_at: Date,
}