use crate::database::Id;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct ReviewCreatePayload {
    pub text: String,
    pub rating: Id, // ReviewRating,
    pub book_id: Id,
    pub user_id: Id,
}

// #[derive(Debug, sqlx::FromRow, Serialize)]
// pub enum ReviewRating {
//     One,
//     Two,
//     Three,
//     Four,
//     Five,
// }

#[derive(Debug, sqlx::FromRow, Serialize)]
pub struct Review {
    pub id: Id,
    pub text: String,
    pub rating: Id, // ReviewRating,
    pub book_id: Id,
    pub user_id: Id,
    // pub created_at: Date,
    // pub updated_at: Date,
}

#[derive(Debug, sqlx::FromRow, Serialize)]
pub struct ReviewReply {
    pub id: Id,
    pub text: String,
    pub rating: Id, // ReviewRating,
    pub book_id: Id,
    pub user_id: Id,
    // join
    pub user_name: String,
    pub user_img: String,
}
