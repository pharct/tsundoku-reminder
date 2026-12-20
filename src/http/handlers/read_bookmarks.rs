use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::{Bookmark, BookmarkPolicy, User};
use crate::workflows::RemindUnreadBookmark;

pub async fn store(user: Authenticated<User>, mut bookmark: Bookmark) -> laravel::Result<Redirect> {
    user.authorize(BookmarkPolicy::update, &bookmark).await?;

    update!(bookmark {
        read_at: laravel::now()
    })
    .await?;

    Ok(Redirect::back())
}

pub async fn destroy(user: Authenticated<User>, mut bookmark: Bookmark) -> laravel::Result<Redirect> {
    user.authorize(BookmarkPolicy::update, &bookmark).await?;

    update!(bookmark {
        read_at: None::<Timestamp>
    })
    .await?;

    RemindUnreadBookmark::start_for(&bookmark).await?;

    Ok(Redirect::back())
}
