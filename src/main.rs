#![allow(unused)]

use axum::Router;
use axum::response::Html;
use axum::routing::get;
use std::net::SocketAddr;
#[tokio::main()]
async fn main() {
    let routes_hello = Router::new().route(
        "/hello",
        get(|| async { Html("Hello <strong>World</strong>") }),
    );

    // region: start server
    let addr = SocketAddr::from(([127, 0, 0, 1], 8070));
    println!("Listening on http://{}", addr);
    axum::Server::bind(&addr)
        .serve(routes_hello.into_make_service())
        .await
        .unwrap();
    // endregion: start server
}
