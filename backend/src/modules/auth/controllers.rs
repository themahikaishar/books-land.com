use super::schemas::{AuthReply, LoginPayload, SignupPayload};
use crate::{
    constances::AUTH_TOKEN,
    database,
    errors::Result,
    libs::token,
    middlewares::AuthContext,
    modules::{app::Reply, users},
};
use axum::Json;
use serde_json::{json, Value};
use tower_cookies::{Cookie, Cookies};

pub async fn signup_handler(
    cookies: Cookies,
    Json(payload): Json<SignupPayload>,
) -> Result<Json<Reply<AuthReply>>> {
    let connection = database::connection().await?;
    // TODO: check user exits based `email`

    let user = super::services::create_user(&connection, payload).await?;

    let token = token::create_token(user)?;

    cookies.add(Cookie::new(AUTH_TOKEN, token.clone()));

    // let body = json!({
    //     "success": true,
    //     "token": token
    // });

    let body = Reply {
        success: true,
        data: AuthReply { token },
    };

    Ok(Json(body))
}

pub async fn login_handler(
    cookies: Cookies,
    Json(payload): Json<LoginPayload>,
) -> Result<Json<Reply<AuthReply>>> {
    let connection = database::connection().await?;

    let user = users::services::get_user_by_email(&connection, &payload.email).await?;

    // TODO: check password and their hash

    let token = token::create_token(user.id)?;

    cookies.add(Cookie::new(AUTH_TOKEN, token.clone()));

    let body = Reply {
        success: true,
        data: AuthReply { token },
    };

    Ok(Json(body))
}

pub async fn logout_handler(cookies: Cookies, auth_context: AuthContext) -> Result<Json<Value>> {
    let connection = database::connection().await?;

    // TODO: remove user device from database
    super::services::logout(&connection, auth_context.user_id()).await?;

    cookies.remove(Cookie::from(AUTH_TOKEN));

    let body = json!({
        "success": true,
    });

    Ok(Json(body))
}

pub async fn auth_user_handler(auth_context: AuthContext) -> Result<Json<Value>> {
    let connection = database::connection().await?;

    let user = users::services::get_user(&connection, auth_context.user_id()).await?;

    let body = json!({
        "success": true,
        "user": user
    });

    Ok(Json(body))
}
