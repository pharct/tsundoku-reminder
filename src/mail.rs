use laravel::mail::Mailable;
use laravel::prelude::*;

use crate::http::handlers::bookmarks;
use crate::models::{Bookmark, User};

#[derive(Mailable)]
#[mail(subject = "まだ読んでいません: {title}")]
pub struct BookmarkReminder {
    #[mail(to)]
    pub user: User,
    pub bookmark: Bookmark,
    pub title: String,
    pub url: String,
}

impl BookmarkReminder {
    pub fn new(user: User, bookmark: Bookmark) -> laravel::Result<Self> {
        let title = bookmark.label().to_owned();
        let url = route!(bookmarks::show, &bookmark)?;

        Ok(Self {
            user,
            bookmark,
            title,
            url,
        })
    }
}

#[derive(Mailable)]
#[mail(subject = "今週の積読ダイジェスト（未読{count}件）")]
pub struct WeeklyDigest {
    #[mail(to)]
    pub user: User,
    pub bookmarks: Vec<Bookmark>,
    pub count: usize,
    pub url: String,
}

impl WeeklyDigest {
    pub fn new(user: User, bookmarks: Vec<Bookmark>) -> laravel::Result<Self> {
        let count = bookmarks.len();
        let url = route!(bookmarks::index)?;

        Ok(Self {
            user,
            bookmarks,
            count,
            url,
        })
    }
}
