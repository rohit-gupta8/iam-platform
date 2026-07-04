use axum::{
    routing::post,
    Router,
};

use crate::handlers::auth_handler;

pub fn auth_routes() -> Router {
    Router::new()
        .route("/auth/register", post(auth_handler::register))
}