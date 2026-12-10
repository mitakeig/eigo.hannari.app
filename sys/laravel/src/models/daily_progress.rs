use laravel::model::{BelongsTo, model};
use laravel::time::civil::Date;

use crate::models::User;

/// One row per user and Asia/Tokyo calendar day.
#[model(table = "daily_progress")]
pub struct DailyProgress {
    pub id: u64,
    pub user_id: u64,
    pub date: Date,
    #[default]
    pub rounds_done: i32,
    #[default]
    pub questions_done: i32,
    #[default]
    pub correct_count: i32,
    #[belongs_to]
    pub user: BelongsTo<User>,
}
