use bcrypt::{hash, DEFAULT_COST};

pub async fn hash_password(password: &str) -> Result<String, bcrypt::BcryptError> {
    let hashed_password = hash(password, DEFAULT_COST)?;
    Ok(hashed_password)
}