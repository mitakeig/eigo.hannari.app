mod dev_data;
mod topics;

pub use dev_data::dev_data;
pub use topics::{TOPIC_NAMES, topics};

use laravel::db::seeder;

/// `laravel db:seed` / `migrate:fresh --seed`: the 12 topics always; demo data only outside production.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    topics().await?;

    if laravel::config().app.env.is_local() {
        dev_data().await?;
    }

    Ok(())
}
