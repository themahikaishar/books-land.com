use super::controllers::{login_handler, logout_handler, signup_handler, auth_user_handler};
use axum::{routing, Router};

pub fn auth_routes() -> Router {
    Router::new()
        .route("/login", routing::post(login_handler))
        .route("/signup", routing::post(signup_handler))
        .route("/logout", routing::post(logout_handler))
        .route("/users", routing::get(auth_user_handler))
}
