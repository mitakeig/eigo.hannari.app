use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

/// One emailed sign-in code. Only the HMAC of the code is stored, never the code itself.
/// A challenge is usable while `consumed_at` is empty, `expires_at` is in the future and
/// `attempts` is below the limit.
#[model]
pub struct LoginChallenge {
    pub id: u64,
    pub user_id: u64,
    pub code_hash: String,
    pub expires_at: Timestamp,
    #[default]
    pub attempts: i16,
    pub consumed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub user: BelongsTo<User>,
}
