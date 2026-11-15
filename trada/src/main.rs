mod app_state;
mod config;
mod error;

use axum::{response::Html, routing::get, Router};

use crate::config::Config;

#[tokio::main]
async fn main() {
    let config = Config::new_from_file("trada.toml");

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("listening on {}", listener.local_addr().unwrap());

    axum::serve(listener, router()).await;
}

async fn handler() -> Html<&'static str> {
    Html("<h1>Hello, World! </h1>")
}

pub fn router() -> Router {
    let app = Router::new().route("/", get(handler));
    app
}
