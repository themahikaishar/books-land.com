use crate::database::Id;
use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct BookCreatePayload {
    pub name: String,
    pub des: String,
    pub img: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GetBookByIdParams {
    pub book_id: Id
}

#[derive(Debug, sqlx::FromRow, Serialize)]
pub struct Book {
    pub id: Id,
    pub name: String,
    pub img: String,
    pub des: String,
    pub user_id: Id,
    // pub is_available: bool,
    // pub created_at: Date,
}


#[derive(Debug, sqlx::FromRow, Serialize, Deserialize)]
pub struct BookReply {
    pub id: Id,
    pub name: String,
    pub img: String,
    pub des: String,
    pub user_id: Id,
    // joins
    pub user_name: String,
    pub user_img: String,
}