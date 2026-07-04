mod config;
mod handlers;
mod models;
mod routes;
mod services;
mod utils;
mod middleware;

use axum::Router;
use dotenvy::dotenv;
use tokio::net::TcpListener;
use crate::config::database::DbPool;

#[tokio::main]
async fn main() {
    dotenv().ok();

    let db: DbPool = config::database::connect_db().await;
    println!("✅ Connected to PostgreSQL");

    let app = Router::new()
        .merge(routes::auth_routes::auth_routes())
        .with_state(db);

    let listener = TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("🚀 Server running at http://127.0.0.1:3000");

    axum::serve(listener, app)
        .await
        .unwrap();
}