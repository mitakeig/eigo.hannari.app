use laravel::db::seeder;
use laravel::model::row;

use crate::models::Topic;

/// The 12 grammar topics (spec §7, decision D-5). Safe to run in production and to run again:
/// existing topics keep their id and only get their `sort_order` refreshed.
pub const TOPIC_NAMES: [&str; 12] = [
    "Tenses",
    "Present perfect",
    "Passive voice",
    "Infinitives",
    "Gerunds",
    "Relative clauses",
    "Conditionals",
    "Comparatives and superlatives",
    "Modal verbs",
    "Reported speech",
    "Participles",
    "Prepositions",
];

#[seeder]
pub async fn topics() -> laravel::Result<()> {
    let rows: Vec<_> = TOPIC_NAMES
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let name = name.to_string();
            let sort_order = (i as i32 + 1) * 10;
            row!(Topic { name, sort_order })
        })
        .collect();

    Topic::upsert(rows, [Topic::name], [Topic::sort_order]).await?;

    Ok(())
}
