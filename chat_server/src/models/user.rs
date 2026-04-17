use argon2::{Argon2, PasswordHasher, PasswordVerifier, password_hash::{ SaltString, rand_core::OsRng}};
use serde::{Deserialize, Serialize};
use sqlx::query_as;

use crate::{AppState, error::AppError, models::User};




#[derive(Deserialize)]
pub struct SignupRequest {
    username: String,
    email: String,
    password: String,
}


#[derive(Deserialize)]
pub struct SigninRequest {
    email: String,
    password: String,
}

#[derive(Serialize)]
pub struct SignupResponse {
    pub token: String,
}
#[derive(Serialize)]
pub struct SigninResponse {
    pub token: String,
}


#[derive(Serialize, sqlx::FromRow, Debug)]
pub struct UserPresence {
    pub id: i64,
    pub username: String,
    pub online: bool,
}

impl SignupRequest {
    pub async fn create_user(&self, state: AppState) -> Result<User, AppError> {
        if let Ok(Some(_user)) = state.fetch_user_by_email(self.email.clone()).await {
            return Err(AppError::UserError(format!("User with email {} already exists", self.email)));
        }
        let password_hash = hash_password(&self.password)?;
        let user = query_as::<_, User> (
            r#"
            INSERT INTO Users (username, email, password_hash) VALUES ($1, $2, $3) RETURNING *
            "#
        )
        .bind(self.username.clone())
        .bind(self.email.clone())
        .bind(password_hash)
        .fetch_one(&state.pool)
        .await?;
        Ok(user)
    }
}

impl SigninRequest {
    pub async fn verify_user(&self, state: AppState) -> Result<User, AppError> {
        let ret = match state.fetch_user_by_email(self.email.clone()).await {
            Ok(None) => {
                return Err(AppError::UserError(format!("User with email {} does not exist", self.email)));
            }
            Ok(Some(user)) => {
                let password_hash = user.password_hash.clone();
                if verify_password(&self.password, &password_hash)? {
                    user
                } else {
                    return Err(AppError::UserError(format!("Incorrect password for user with email {}", self.email.clone())));
                }
            }
            _ => {
                return Err(AppError::UserError(format!("Error occurred while fetching user with email {}", self.email)));
            }
        };
        Ok(ret)
    }
}

pub fn hash_password(password: &str) -> Result<String, AppError> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let password_hash = argon2.hash_password(password.as_bytes(), &salt)?.to_string();
    Ok(password_hash)
}

pub fn verify_password(password: &str, password_hash: &str) -> Result<bool, AppError> {
    let argon2 = Argon2::default();
    let password_hash = argon2::PasswordHash::new(password_hash)?;
    let is_match = argon2.verify_password(password.as_bytes(), &password_hash).is_ok();
    Ok(is_match)
}

impl AppState {
    pub async fn fetch_user_by_email(&self, email: impl Into<String>) -> Result<Option<User>, AppError> {
        let email = email.into();
        let res = sqlx::query_as::<_, User>(
            r#"
            SELECT * FROM Users WHERE email = $1
            "#
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await?;
        Ok(res)
    }

    pub async fn fetch_users_by_ids(&self, ids: &[i64]) -> Result<Vec<User>, AppError> {
        let users = sqlx::query_as::<_, User>(
            r#"
            SELECT * FROM Users WHERE id = ANY($1)
            "#,
        )
        .bind(ids)
        .fetch_all(&self.pool)
        .await?;
        Ok(users)
    }


    pub async fn upsert_presence(&self, user_id: i64) -> Result<(), AppError> {
        sqlx::query(
            r#"
            INSERT INTO UserPresence (user_id, last_seen_at) VALUES ($1, CURRENT_TIMESTAMP)
            ON CONFLICT (user_id) DO UPDATE SET last_seen_at = CURRENT_TIMESTAMP
            "#
        )
        .bind(user_id)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn delete_presence(&self, user_id: i64) -> Result<(), AppError> {
        sqlx::query(
            r#"
            DELETE FROM UserPresence WHERE user_id = $1
            "#
        )
        .bind(user_id)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn list_online_users_in_chat(&self, chat_id: i64) -> Result<Vec<UserPresence>, AppError> {
        let users = sqlx::query_as::<_, UserPresence>(
            r#"
            SELECT u.id, u.username, COALESCE(CURRENT_TIMESTAMP - up.last_seen_at < INTERVAL '15 seconds', false) as online
                FROM Users as u
                LEFT JOIN UserPresence up ON u.id = up.user_id
                WHERE u.id in (SELECT unnest(members) FROM Chat WHERE id = $1)
            "#
        )
        .bind(chat_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(users)
    }
}
