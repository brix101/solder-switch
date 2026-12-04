mod inspire;
pub mod low_stock;
mod resize_photos;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    // 08:00 UTC. Locally, `laravel stock:alert` sends it right away.
    schedule.command("stock:alert").daily_at("08:00");
}
