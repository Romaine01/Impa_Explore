mod booking_worker;
mod inspire;
mod make_admin;
mod notification_worker;
mod photo_cleanup_worker;
mod seed_destinations;
mod seed_guides;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
}
