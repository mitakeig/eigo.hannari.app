use laravel::model::{HasMany, model};

use crate::models::Question;

#[model]
pub struct Topic {
    pub id: u64,
    pub name: String,
    #[default]
    pub sort_order: i32,
    #[has_many]
    pub questions: HasMany<Question>,
}
