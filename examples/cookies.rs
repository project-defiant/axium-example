use axum::{Router, routing::get};
use std::net::SocketAddr;
use tower_cookies::{Cookie, CookieManagerLayer, Cookies};
// For signed/private cookies:
// use tower_cookies::{SignedCookies, PrivateCookies, Key};

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/cookie-basic", get(set_basic_cookie))
        .route("/cookie-basic", get(get_basic_cookie))
        .layer(CookieManagerLayer::new());

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    axum::serve(addr, app.into_make_service()).await.unwrap();
}

async fn set_basic_cookie(cookies: Cookies) -> String {
    cookies.add(Cookie::new("basic", "42"));
    "Basic cookie set".into()
}

async fn get_basic_cookie(cookies: Cookies) -> String {
    match cookies.get("basic") {
        Some(c) => format!("Found: {}", c.value()),
        None => "No cookie found".into(),
    }
}
