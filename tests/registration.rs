use app::http::handlers::bookmarks;
use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_registration_page_renders(app: Application) {
    app.get("/register")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/Register");
}

#[laravel::test]
async fn guests_can_register(app: Application) -> laravel::Result<()> {
    let response = app
        .post("/register")
        .form([
            ("name", "Taylor"),
            ("email", "Taylor@Example.com"),
            ("password", "password123"),
            ("password_confirmation", "password123"),
        ])
        .await;

    let user = User::query()
        .filter(User::email.eq("taylor@example.com"))
        .first_or_fail()
        .await?;

    response
        .assert_redirect_to_route(bookmarks::index, ())
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn registration_needs_a_unique_email_and_a_confirmed_password(app: Application) -> laravel::Result<()> {
    let existing = User::factory().create().await?;

    app.post("/register")
        .from("/register")
        .form([
            ("name", "Taylor"),
            ("email", existing.email.as_str()),
            ("password", "password123"),
            ("password_confirmation", "different123"),
        ])
        .await
        .assert_redirect_back_with_errors(&["email", "password"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn signed_in_users_are_sent_home_from_the_registration_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/register")
        .acting_as(&user)
        .await
        .assert_redirect_to_route(bookmarks::index, ());

    Ok(())
}
