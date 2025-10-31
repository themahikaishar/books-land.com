use crate::constances::AUTH_TOKEN;
use crate::database::Id;
use crate::errors::{Error, Result};
use crate::libs::token;
use axum::{
    async_trait,
    extract::{FromRequestParts, Request},
    http::request::Parts,
    middleware::Next,
    response::Response,
};
use tower_cookies::{Cookie, Cookies};

/// AuthContext
///
/// Stores authencation base datas.
#[derive(Clone)]
pub struct AuthContext {
    user_id: Id,
}

impl AuthContext {
    pub fn new(user_id: Id) -> Self {
        Self { user_id }
    }

    pub fn user_id(&self) -> Id {
        self.user_id
    }
}

/// AuthContextResolver
///
/// A middleware to achive `AuthContext`.
///
/// Reads `AUTH_TOKEN` cookies, validate it,
/// and store `AuthContext` in `Axum::Extension`
pub async fn auth_context_resolver(
    cookies: Cookies,
    mut req: Request,
    next: Next,
) -> Result<Response> {
    let auth_token = req
        .headers()
        .get("authorization")
        .ok_or(Error::AuthFailNoAuthToken)
        .map(|value| value.to_str().unwrap_or("").to_string());

    println!("---       {:?}", auth_token);

    let auth_context = match auth_token.and_then(|value| token::parse_token(&value)) {
        Ok((user_id, _exp, _sign)) => Ok(AuthContext::new(user_id)),
        Err(e) => Err(e),
    };
    println!("          {:?}", auth_context);

    if auth_context.is_err() {
        cookies.remove(Cookie::from(AUTH_TOKEN));
    }

    req.extensions_mut().insert(auth_context);

    Ok(next.run(req).await)
}

/// Auth Context Extractor
///
/// Extract `AuthContext` from `Axum::Extension`
#[async_trait]
impl<S: Send + Sync> FromRequestParts<S> for AuthContext {
    type Rejection = Error;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self> {
        parts
            .extensions
            .get::<Result<AuthContext>>()
            .ok_or(Error::AuthFailNoAuthToken)?
            .clone()
    }
}
