use laravel::model::update;
use laravel::queue::{Queueable, job};

use crate::actions;
use crate::models::Bookmark;

#[derive(Queueable)]
pub struct FetchBookmarkTitle {
    pub bookmark: Bookmark,
}

#[job(tries = 3, backoff = [10.seconds(), 1.minutes()], timeout = 30.seconds())]
impl FetchBookmarkTitle {
    async fn handle(self) -> laravel::Result<()> {
        let mut bookmark = self.bookmark;

        if bookmark.title.is_some() {
            return Ok(());
        }

        if let Some(title) = actions::titles::fetch(&bookmark.url).await? {
            update!(bookmark { title: Some(title) }).await?;
        }

        Ok(())
    }
}
