use laravel::model::{BelongsTo, model};
use laravel::time::civil::{Date, Time};

use crate::models::User;

#[model]
pub struct Setting {
    pub id: u64,
    pub user_id: u64,
    /// 3, 5 or 10 (CHECK constraint).
    #[default]
    pub daily_goal_rounds: i16,
    pub reminder_time: Option<Time>,
    pub exam_date: Option<Date>,
    #[default]
    pub target_level: String,
    #[belongs_to]
    pub user: BelongsTo<User>,
}
