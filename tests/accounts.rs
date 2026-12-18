use laravel::hash;
use laravel::model::create;
use laravel::testing::prelude::*;

use app::accounts::User;

#[laravel::test]
async fn the_login_page_renders(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Accounts/Login");
}

#[laravel::test]
async fn users_log_in_with_their_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/profile")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/profile").await.assert_redirect_to("/login");
    app.get("/qr-codes/create").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_home_page_leads_to_the_profile(app: Application) {
    app.get("/").await.assert_redirect_to("/profile");
}

#[laravel::test]
async fn logged_in_users_skip_the_login_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/login").acting_as(&user).await.assert_redirect_to("/profile");

    Ok(())
}

#[laravel::test]
async fn users_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn there_is_no_registration(app: Application) {
    app.get("/register").await.assert_not_found();
    app.post("/register").await.assert_not_found();
}

#[laravel::test]
async fn user_create_adds_a_user_who_can_log_in(app: Application) -> laravel::Result<()> {
    app.command("user:create")
        .expects_question("What is the user's name?", "Ana Pop")
        .expects_question("What is their email address?", "Ana@Example.com")
        .expects_password("Choose a password", "correct-horse")
        .expects_password("Confirm the password", "correct-horse")
        .await
        .assert_successful();

    let user = User::query()
        .filter(User::email.eq("ana@example.com"))
        .first_or_fail()
        .await?;
    assert_eq!(user.name, "Ana Pop");
    assert!(hash::check("correct-horse", &user.password).await);

    app.post("/login")
        .form([("email", "ana@example.com"), ("password", "correct-horse")])
        .await
        .assert_redirect_to("/profile");

    Ok(())
}

#[laravel::test]
async fn user_create_accepts_options(app: Application) {
    app.command("user:create --name Ana --email ana@example.com")
        .expects_password("Choose a password", "correct-horse")
        .expects_password("Confirm the password", "correct-horse")
        .await
        .assert_successful();

    app.assert_database_has("users", json!({ "name": "Ana", "email": "ana@example.com" }))
        .await;
}

#[laravel::test]
async fn user_create_rejects_a_taken_email(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "ana@example.com" }).await?;

    app.command("user:create --name Ana --email ana@example.com")
        .await
        .assert_failed();

    app.assert_database_count("users", 1).await;

    Ok(())
}

#[laravel::test]
async fn user_create_requires_matching_passwords(app: Application) {
    app.command("user:create --name Ana --email ana@example.com")
        .expects_password("Choose a password", "correct-horse")
        .expects_password("Confirm the password", "battery-staple")
        .await
        .assert_failed();

    app.assert_database_empty("users").await;
}
