use crate::errors::Result;
use axum::{extract::Request, middleware::Next, response::Response};

/// AuthRequried
///
/// A middleware which must need `AuthContext`
///
///
///
/// Usage:
///  
/// ```
/// Router.route_layer(middleware::from(middlewares::auth_required_middleware));
/// ```
pub async fn auth_required(req: Request, next: Next) -> Result<Response> {
    // TODO: check is authencated
    
    Ok(next.run(req).await)
}
