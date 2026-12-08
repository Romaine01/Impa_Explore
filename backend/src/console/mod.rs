mod booking_worker;
mod inspire;
mod make_admin;
mod notification_worker;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
}
