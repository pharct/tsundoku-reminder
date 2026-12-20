use laravel::mail;
use laravel::queue::{Queueable, job};

use crate::mail::WeeklyDigest;
use crate::models::{Bookmark, User};

#[derive(Queueable)]
pub struct SendWeeklyDigest;

#[job]
impl SendWeeklyDigest {
    async fn handle(self) -> laravel::Result<()> {
        let users = User::query()
            .has_where(User::bookmarks, Bookmark::is_unread())
            .get()
            .await?;

        for user in users {
            let bookmarks = user
                .bookmarks()
                .filter(Bookmark::is_unread())
                .oldest(Bookmark::created_at)
                .get()
                .await?;

            mail::queue(WeeklyDigest::new(user, bookmarks)?).await?;
        }

        Ok(())
    }
}
