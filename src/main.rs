use std::process::Command;
use axum::{http::StatusCode, response::Html, routing::get, Router};

const MAC: &str = "a8:a1:59:6f:72:d5";

async fn wake_desktop() -> Result<Html<&'static str>, StatusCode> {
    Command::new("wakeonlan")
        .arg(MAC)
        .status()
        .map(|_| Html("desktop awoken"))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let app = Router::new()
        .route("/api/v1/desktop/wake", get(wake_desktop));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    axum::serve(listener, app)
        .await
        .unwrap();
}

