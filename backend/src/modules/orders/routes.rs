use super::controllers::{create_order_handler, get_order_handler, get_orders_handler};
use axum::{routing, Router};

pub fn order_routes() -> Router {
    Router::new()
        .route("/", routing::post(create_order_handler))
        .route("/", routing::get(get_orders_handler))
        .route("/:order_id", routing::get(get_order_handler))
}
