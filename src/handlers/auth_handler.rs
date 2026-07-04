use axum::{
    extract::{Json, State},
    http::StatusCode,
    response::IntoResponse,
};

use crate::{
    config::database::DbPool,
    models::user::{
        RegisterRequest,
        RegisterResponse,
        LoginRequest,
        LoginResponse,
    },
    services::auth_service,
    utils::jwt,
};
pub async fn register(
    State(db): State<DbPool>,
    Json(payload): Json<RegisterRequest>,
) -> impl IntoResponse {

    match auth_service::create_user(&db, &payload).await {
        Ok(_) => (
            StatusCode::CREATED,
            Json(RegisterResponse {
                message: "User registered successfully".to_string(),
            }),
        ),
        Err(err) => {
             println!("Database Error: {:?}", err);

             (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(RegisterResponse {
                    message: "Failed to register user".to_string(),
                }),
            )
        }
    }
}
pub async fn login(
    State(db): State<DbPool>,
    Json(payload): Json<LoginRequest>,
) -> impl IntoResponse {

    match auth_service::login_user(&db, &payload).await {
        Ok(user) => {
            let token = jwt::generate_token(user.id.to_string()).unwrap();

            (
                StatusCode::OK,
                Json(LoginResponse {
                    token,
                }),
            )
        },
        Err(err) => (
            StatusCode::UNAUTHORIZED,
            Json(LoginResponse {
                token: err,
            }),
        ),
    }
}
pub async fn profile() -> impl IntoResponse {
    (
        StatusCode::OK,
        Json(serde_json::json!({
            "message": "Welcome! This is a protected route."
        })),
    )
}