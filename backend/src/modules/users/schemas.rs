use crate::database::Id;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct GetUserByIdParams {
    pub user_id: Id,
}

// #[derive(Debug, Serialize)]
// pub enum PasswordHasher {
//     One,
//     Two,
//     Three,
// }

#[derive(Debug, sqlx::FromRow, Serialize)]
pub struct User {
    pub id: Id,
    pub name: String,
    pub img: String,
    pub email: String,
    pub pass: String,
    // pub hasher: PasswordHasher,
    // pub created_at: Date,
}

#[derive(Debug, sqlx::FromRow, Serialize)]
pub struct UserReply {
    pub id: Id,
    pub name: String,
    pub img: String,
}

// impl From<User> for UserReply {
//     fn from(self) -> UserReply {
//         UserReply {
//             id: self.id,
//             name: self.name,
//             img: self.img
//         }
//     }
// }
