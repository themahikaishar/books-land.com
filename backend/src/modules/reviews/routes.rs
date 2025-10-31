use super::controllers::{create_review_handler, get_reviews_handler};
use axum::{routing, Router};

pub fn review_routes() -> Router {
    Router::new()
        .route("/", routing::post(create_review_handler))
        .route("/", routing::get(get_reviews_handler))
}
