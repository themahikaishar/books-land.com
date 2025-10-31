use super::controllers::get_user_handler;
use axum::{routing, Router};

pub fn user_routes() -> Router {
    Router::new()
        .route("/:user_id", routing::post(get_user_handler))
}
