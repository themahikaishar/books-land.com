use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub struct SignupPayload {
    pub name: String,
    pub email: String,
    pub pass: String,
}

#[derive(Deserialize)]
pub struct LoginPayload {
    pub email: String,
    pub pass: String,
}


#[derive(Debug, Serialize, Deserialize)] 
pub struct AuthReply {
    pub token: String,
}