use bcrypt::{hash, DEFAULT_COST};
use sqlx::PgPool;
use uuid::Uuid;

use crate::models::user::{RegisterRequest,LoginRequest,User};
pub async fn hash_password(password: &str) -> Result<String, bcrypt::BcryptError> {
    let hashed_password = hash(password, DEFAULT_COST)?;
    Ok(hashed_password)
}
//adding hash password fucntion
pub async fn create_user(
    db: &PgPool,
    payload: &RegisterRequest,
) -> Result<(), sqlx::Error> {

    let hashed_password = hash(&payload.password, DEFAULT_COST).unwrap();

    sqlx::query(
        r#"
        INSERT INTO users (id, name, email, password_hash)
        VALUES ($1, $2, $3, $4)
        "#
    )
    .bind(Uuid::new_v4())
    .bind(&payload.name)
    .bind(&payload.email)
    .bind(&hashed_password)
    .execute(db)
    .await?;

    Ok(())
}
use bcrypt::verify;



pub async fn login_user(
    db: &PgPool,
    payload: &LoginRequest,
) -> Result<User, String> {

    let user = sqlx::query_as::<_, User>(
        r#"
        SELECT *
        FROM users
        WHERE email = $1
        "#
    )
    .bind(&payload.email)
    .fetch_one(db)
    .await
    .map_err(|_| "User not found".to_string())?;

    let is_valid = verify(&payload.password, &user.password_hash)
        .map_err(|_| "Password verification failed".to_string())?;

    if !is_valid {
        return Err("Invalid password".to_string());
    }

    Ok(user)
}