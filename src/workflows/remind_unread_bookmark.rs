use laravel::mail;
use laravel::queue::Queueable;
use laravel::time::ToSpan;
use laravel::workflow::{Run, Started, workflow};

use crate::mail::BookmarkReminder;
use crate::models::Bookmark;

/// Days after saving on which an unread bookmark is brought up again.
pub const REMIND_ON_DAYS: [i64; 2] = [3, 7];

#[derive(Queueable)]
pub struct RemindUnreadBookmark {
    pub bookmark_id: u64,
}

impl RemindUnreadBookmark {
    /// One run per bookmark: starting again while a run is active returns that run.
    pub async fn start_for(bookmark: &Bookmark) -> laravel::Result<Started> {
        Self {
            bookmark_id: bookmark.id,
        }
        .start()
        .unique(format!("bookmarks.{}.remind", bookmark.id))
        .await
    }

    async fn remind(&self) -> laravel::Result<bool> {
        let Some(bookmark) = Bookmark::query().with(Bookmark::user).find(self.bookmark_id).await? else {
            return Ok(false);
        };

        if bookmark.read_at.is_some() {
            return Ok(false);
        }

        let user = (*bookmark.user).clone();

        mail::send(BookmarkReminder::new(user, bookmark)?).await?;

        Ok(true)
    }
}

#[workflow(name = "bookmarks.remind")]
impl RemindUnreadBookmark {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        let mut waited = 0;

        for day in REMIND_ON_DAYS {
            run.sleep((day - waited).days()).await?;
            waited = day;

            let still_unread = run.step(format!("remind on day {day}"), self.remind()).await?;

            if !still_unread {
                break;
            }
        }

        Ok(())
    }
}
