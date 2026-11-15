mod app_state;
mod config;
mod error;
mod domains;
mod cli;
mod db;

use axum::{response::Html, routing::get, Router};

use crate::{config::Config, error::ProgramError};
use app_state::AppState;

#[tokio::main]
async fn main() -> Result<(), ProgramError> {
    let config = Config::new_from_file("trada.toml")?;

    let app_state = AppState::init_from_config(config).await?;

    db::init_database(&app_state.db_pool).await?;

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    axum::serve(listener, get_router(app_state)).await?;

    Ok(())
}

pub fn get_router(app_state: AppState) -> Router {
    Router::new()
        .route("/", get(handler))
        .nest("/youtube", domains::youtube::router::router())
        .with_state(app_state)
}

async fn handler() -> Html<&'static str> {
    Html("<h1>Hello, World! </h1>")
}

