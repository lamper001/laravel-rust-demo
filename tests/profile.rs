use app::models::User;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_view_their_profile(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/profile")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Profile/Edit");

    Ok(())
}

#[laravel::test]
async fn users_can_update_their_profile(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/profile")
        .acting_as(&user)
        .form([
            ("name", "新名字"),
            ("email", "new@example.com"),
            ("username", "new_username"),
        ])
        .await
        .assert_redirect();

    app.assert_database_has(
        "users",
        json!({ "id": user.id, "name": "新名字", "email": "new@example.com", "username": "new_username" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn users_can_change_their_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "secret123" }).await?;

    app.put("/profile/password")
        .acting_as(&user)
        .form([
            ("current_password", "secret123"),
            ("password", "newsecret123"),
            ("password_confirmation", "newsecret123"),
        ])
        .await
        .assert_redirect();

    let saved = User::find_or_fail(user.id).await?;
    assert!(laravel::hash::check("newsecret123", &saved.password).await);

    Ok(())
}

#[laravel::test]
async fn changing_password_requires_the_current_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "secret123" }).await?;

    app.put("/profile/password")
        .acting_as(&user)
        .from("/profile")
        .form([
            ("current_password", "wrong-password"),
            ("password", "newsecret123"),
            ("password_confirmation", "newsecret123"),
        ])
        .await
        .assert_redirect_back_with_errors(&["current_password"]);

    Ok(())
}

#[laravel::test]
async fn users_can_upload_their_avatar(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/profile/avatar")
        .acting_as(&user)
        .attach("avatar", Attachment::fake_image("avatar.png", 64, 64))
        .await
        .assert_redirect();

    app.assert_database_has(
        "user_avatars",
        json!({ "user_id": user.id, "avatar_type": "image/png" }),
    )
    .await;

    app.get("/profile/avatar").acting_as(&user).await.assert_ok();

    Ok(())
}
