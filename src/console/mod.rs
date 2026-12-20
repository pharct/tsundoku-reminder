mod inspire;

use laravel::schedule::{self, Schedule, Weekday};

use crate::jobs::SendWeeklyDigest;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();

    // The scheduler runs in UTC: Sunday 23:00 UTC is Monday 08:00 in Japan.
    schedule.job(SendWeeklyDigest).weekly_on(Weekday::Sunday, "23:00");

    schedule.command("workflow:recover").every_five_minutes();
    schedule.command("workflow:prune").daily();
}
