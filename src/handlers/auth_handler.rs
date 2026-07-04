use axum::{
    extract::{Json, State},
    http::StatusCode,
    response::IntoResponse,
};

use crate::{
    config::database::DbPool,
    models::user::{RegisterRequest, RegisterResponse},
    services::auth_service,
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