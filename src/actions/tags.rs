use laravel::model::create;

use crate::models::{Bookmark, Tag, User};

pub async fn sync(user: &User, bookmark: &Bookmark, names: &str) -> laravel::Result<()> {
    let mut tag_ids = Vec::new();

    for name in parse(names) {
        let tag = Tag::first_or_create(Tag::user_id.eq(user.id) & Tag::name.eq(name), create!(Tag { .. })).await?;

        tag_ids.push(tag.id);
    }

    bookmark.tags().sync(&tag_ids).await?;

    Ok(())
}

fn parse(names: &str) -> Vec<&str> {
    let mut parsed: Vec<&str> = Vec::new();

    for name in names.split([',', '、']).map(str::trim) {
        if !name.is_empty() && !parsed.contains(&name) {
            parsed.push(name);
        }
    }

    parsed
}
