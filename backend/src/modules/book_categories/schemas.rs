use crate::database::Id;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct BookCategoriesCreatePayload {
    pub category_id: Id,
    pub book_id: Id,
}

#[derive(Debug, sqlx::FromRow, Serialize)]
pub struct BookCategories {
    pub category_id: Id,
    pub book_id: Id,
    // pub is_available: bool,
    // pub created_at: Date,
}
