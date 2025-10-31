use crate::database::Id;
use serde::{Serialize, Deserialize};


#[derive(Debug, Deserialize)]
pub struct OrderCreatePayload {
    pub address: String,
    pub book_id: Id,
}

#[derive(Debug, Deserialize)]
pub struct GetOrderByIdParams {
    pub order_id: Id
}


// #[derive(Debug, sqlx::FromRow, Serialize)]
// pub enum OrderState {
//     Pending,
//     Delivering,
//     Received,
// }

#[derive(Debug, sqlx::FromRow, Serialize)]
pub struct Order {
    pub id: Id,
    pub state: Id, // OrderState,
    pub address: String,
    pub book_id: Id,
    pub user_id: Id,
    // pub created_at: Date,
    // pub updated_at: Date,
}

#[derive(Debug, sqlx::FromRow, Serialize)]
pub struct OrderReply {
    pub id: Id,
    pub state:  Id, // OrderState,
    pub address: String,
    pub book_id: Id,
    pub user_id: Id,
    // join
    pub user_name: String,
    pub user_img: String,
    pub book_name: String,
    pub book_img: String,
}