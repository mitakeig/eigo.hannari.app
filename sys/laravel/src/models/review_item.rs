use laravel::db::Condition;
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Question, User};

#[model]
pub struct ReviewItem {
    pub id: u64,
    pub user_id: u64,
    pub question_id: u64,
    /// 1..=4 → intervals [1, 3, 7, 14] days.
    pub step: i16,
    pub due_at: Timestamp,
    pub graduated_at: Option<Timestamp>,
    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub question: BelongsTo<Question>,
}

impl ReviewItem {
    /// Not graduated yet.
    pub fn open() -> Condition {
        ReviewItem::graduated_at.is_null()
    }
}
