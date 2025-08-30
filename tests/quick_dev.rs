#![allow(unused)]

use anyhow::Result;
use serde_json::json;

#[tokio::test]
async fn quick_dev() -> Result<()> {
    let hc = httpc_test::new_client("http://localhost:8070").unwrap();
    hc.do_get("/hello?name=Szymon").await?.print().await?;
    hc.do_get("/hello2/Szymon").await?.print().await?;
    // hc.do_get("/static/index.html").await?.print().await?;

    let req_login = hc.do_post("/api/login", json!({"username": "demo1", "pwd": "welcome"}));
    req_login.await?.print().await?;
    hc.do_get("/hello?name=Szymon").await?.print().await?;

    let req_create_ticket = hc.do_post(
        "/api/tickets",
        json!({
            "title": "Ticket AAA"
        }),
    );
    req_create_ticket.await?.print().await?;

    hc.do_delete("/api/tickets/1").await?.print().await?;

    hc.do_get("/api/tickets").await?.print().await?;

    Ok(())
}
