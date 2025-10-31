use crate::middlewares::{auth_context_resolver, response_mapper};
use axum::{middleware, Router};
use tower_cookies::CookieManagerLayer;

pub mod app;
pub mod auth;
pub mod book_categories;
pub mod books;
pub mod categories;
pub mod orders;
pub mod reviews;
pub mod users;

pub fn all_routes() -> Router {
    Router::new()
        .nest("/api", api_routes())
        .layer(middleware::map_response(response_mapper))
        .layer(middleware::from_fn(auth_context_resolver))
        .layer(CookieManagerLayer::new())
}

pub fn api_routes() -> Router {
    Router::new()
        .nest("/auth", auth::routes::auth_routes())
        .nest("/users", users::routes::user_routes())
        .nest("/books", books::routes::book_routes())
        .nest("/reviews", reviews::routes::review_routes())
        .nest("/orders", orders::routes::order_routes())
        .nest("/categories", categories::routes::category_routes())
}
