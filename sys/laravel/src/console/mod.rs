mod inspire;
mod questions_import;
mod user_create;
mod user_two_factor;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
}
