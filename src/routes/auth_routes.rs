use axum::{
    routing::post,
    Router,
};

use crate::{
    config::database::DbPool,
    handlers::auth_handler,
};

pub fn auth_routes() -> Router<DbPool> {
    Router::new()
        .route("/auth/register", post(auth_handler::register))
        .route("/auth/login", post(auth_handler::login))
}