use super::controllers::create_category_handler;
use axum::{routing, Router};

pub fn category_routes() -> Router {
    Router::new()
        .route("/", routing::get(create_category_handler))
}
