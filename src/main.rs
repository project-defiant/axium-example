#![allow(unused)]

use crate::model::ModelController;
use crate::routes_login::routes;

pub use self::error::{Error, Result};
pub use self::web::routes_login;
use axum::Router;
use axum::extract::Path;
use axum::extract::Query;
use axum::middleware;
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use axum::routing::get_service;
use serde::Deserialize;
use std::net::SocketAddr;
use std::option::Option;
use tower_cookies::{Cookie, CookieManagerLayer};
use tower_http::services::ServeDir;
mod error;
mod model;
mod web;

#[tokio::main()]
async fn main() -> Result<()> {
    let mc = ModelController::new().await?;
    let routes_all = Router::new()
        .merge(routes_hello())
        .merge(routes_login::routes())
        .nest("/api", web::routes_tickets::route(mc.clone()))
        .layer(middleware::map_response(main_response_mapper))
        .layer(CookieManagerLayer::new())
        .fallback_service(routes_static());

    // region: start server
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8070")
        .await
        .unwrap();
    println!("Listening on http://{}", listener.local_addr().unwrap());
    axum::serve(listener, routes_all).await.unwrap();
    Ok(())
    // endregion: start server
}

async fn main_response_mapper(res: Response) -> Response {
    println!("->> {:<12} - RESPONSE_MAPPER - {res:?}", "MAPPER");

    println!();
    res
}

fn routes_hello() -> Router {
    Router::new()
        .route("/hello", get(handler_hello))
        .route("/hello2/:name", get(handler_hello2))
}

fn routes_static() -> Router {
    Router::new().nest_service("/", get_service(ServeDir::new("./")))
}

async fn handler_hello(params: Query<HelloParams>) -> impl IntoResponse {
    println!("->> {:<12} - hander_hello - {params:?}", "HANDLER");

    let name = params.name.as_deref().unwrap_or("World!");
    Html(format!("Hello <strong>{name}</strong>"))
}

async fn handler_hello2(Path(name): Path<String>) -> impl IntoResponse {
    println!("->> {:<12} - hander_hello2 - {name:?}", "HANDLER");
    Html(format!("Hello <strong>{name}</strong>"))
}

#[derive(Debug, Deserialize)]
struct HelloParams {
    name: Option<String>,
}
