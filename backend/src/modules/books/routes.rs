use super::controllers::{create_book_handler, get_book_handler, get_books_handler};
use axum::{routing, Router};

pub fn book_routes() -> Router {
    Router::new()
        .route("/", routing::post(create_book_handler))
        .route("/", routing::get(get_books_handler))
        .route("/:book_id", routing::get(get_book_handler))
}
