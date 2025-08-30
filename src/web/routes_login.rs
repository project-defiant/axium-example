use axum::extract::FromRequest;
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::web::AUTH_TOKEN;
use crate::{Error, Result};
use tower_cookies::Cookie;
use tower_cookies::Cookies;
pub fn routes() -> Router {
    Router::new().route("/api/login", axum::routing::post(api_login))
}

async fn api_login(cookies: Cookies, payload: Json<LoginPayload>) -> Result<Json<Value>> {
    println!("->> {:<12} - api_login - {payload:?}", "HANDLER");

    // TODO: Implement real db/auth logic
    if payload.username != "demo1" || payload.pwd != "welcome" {
        return Err(Error::LoginFail);
    }
    cookies.add(Cookie::new(AUTH_TOKEN, "user-1.exp.sign"));

    // TODO: Set cookies

    let body = Json(json!({"result": {"success": true}}));

    Ok(body)
}

#[derive(Debug, Deserialize)]
struct LoginPayload {
    username: String,
    pwd: String,
}
