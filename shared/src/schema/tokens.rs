use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Represents an issued token (for storage/logging/debugging)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenRecord {
    pub id: Uuid,
    pub user_id: Uuid,
    pub token_type: TokenType, // access or refresh
    pub token: String,         // hashed if stored in DB
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

/// Enum for differentiating token types
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "token_type", rename_all = "lowercase")]
pub enum TokenType {
    Access,
    Refresh,
}

/// For creating a new token record in the DB
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewToken {
    pub user_id: Uuid,
    pub token_type: TokenType,
    pub token: String,
    pub expires_at: DateTime<Utc>,
}

/// Returned to the client after login/refresh
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenPair {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: i64, // seconds for the access token
}
