use std::{env, time::{SystemTime, UNIX_EPOCH}};

use jsonwebtoken::{encode, EncodingKey, Header};
use crate::models::claims::Claims;

pub fn generate_token(user_id: String) -> Result<String, jsonwebtoken::errors::Error> {
    let secret = env::var("JWT_SECRET")
        .expect("JWT_SECRET not found");

    let expiration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
        + 24 * 60 * 60; // 24 hours

    let claims = Claims {
        sub: user_id,
        exp: expiration as usize,
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
}
use jsonwebtoken::{decode, DecodingKey, Validation};

pub fn verify_token(
    token: &str,
) -> Result<Claims, jsonwebtoken::errors::Error> {
    let secret = env::var("JWT_SECRET")
        .expect("JWT_SECRET not found");

    let data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )?;

    Ok(data.claims)
}