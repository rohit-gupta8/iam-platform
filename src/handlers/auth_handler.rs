use axum::{
    extract::Json,
    http::StatusCode,
    response::IntoResponse,
};

use crate::{
    models::user::{RegisterRequest, RegisterResponse},
    services::auth_service,
};

pub async fn register(
    Json(payload): Json<RegisterRequest>,
) -> impl IntoResponse {

    let _hashed_password =
        auth_service::hash_password(&payload.password)
            .await
            .unwrap();

    (
        StatusCode::CREATED,
        Json(RegisterResponse {
            message: "User registered successfully".to_string(),
        }),
    )
}