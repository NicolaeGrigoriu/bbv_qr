use laravel::hash;
use laravel::model::create;
use laravel::testing::prelude::*;

use app::accounts::{User, invitation};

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

fn path(link: &str) -> String {
    let token = link.rsplit_once("/invitations/").expect("an invitation link").1;
    format!("/invitations/{token}")
}

#[laravel::test]
async fn user_create_prints_a_one_time_link(app: Application) {
    app.command("user:create")
        .expects_question("What is the user's name?", "Ana Pop")
        .expects_question("What is their email address?", "Ana@Example.com")
        .await
        .assert_successful()
        .assert_output_contains("/invitations/");

    app.assert_database_has("users", json!({ "name": "Ana Pop", "email": "ana@example.com" }))
        .await;
    app.assert_database_count("invitations", 1).await;
}

#[laravel::test]
async fn user_create_accepts_options(app: Application) {
    app.command("user:create --name Ana --email ana@example.com --hours 24")
        .await
        .assert_successful()
        .assert_error_output_contains("valid for 24 hours");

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
    app.assert_database_empty("invitations").await;

    Ok(())
}

#[laravel::test]
async fn user_invite_replaces_the_previous_link(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "ana@example.com" }).await?;
    let old_link = invitation::issue(&user, 72).await?;

    app.command("user:invite --email ana@example.com")
        .await
        .assert_successful()
        .assert_output_contains("/invitations/");

    app.assert_database_count("invitations", 1).await;
    app.get(path(&old_link))
        .await
        .assert_inertia()
        .component("Accounts/InvitationExpired");

    app.command("user:invite --email nobody@example.com")
        .await
        .assert_failed();

    Ok(())
}

#[laravel::test]
async fn the_link_shows_the_set_password_form(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let link = invitation::issue(&user, 72).await?;

    app.get(path(&link))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Accounts/SetPassword")
        .equals("email", user.email.as_str());

    app.get("/invitations/not-a-real-token")
        .await
        .assert_inertia()
        .component("Accounts/InvitationExpired");

    Ok(())
}

#[laravel::test]
async fn setting_a_password_logs_in_and_uses_up_the_link(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let link = invitation::issue(&user, 72).await?;

    app.put(path(&link))
        .form([
            ("password", "correct-horse"),
            ("password_confirmation", "correct-horse"),
        ])
        .await
        .assert_redirect_to("/profile")
        .assert_authenticated_as(&user);

    let user = User::find_or_fail(user.id).await?;
    assert!(hash::check("correct-horse", &user.password).await);
    app.assert_database_empty("invitations").await;

    app.get(path(&link))
        .await
        .assert_inertia()
        .component("Accounts/InvitationExpired");

    Ok(())
}

#[laravel::test]
async fn links_expire(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let link = invitation::issue(&user, 72).await?;

    app.travel(73.hours());

    app.put(path(&link))
        .form([
            ("password", "correct-horse"),
            ("password_confirmation", "correct-horse"),
        ])
        .await
        .assert_inertia()
        .component("Accounts/InvitationExpired");

    let user = User::find_or_fail(user.id).await?;
    assert!(!hash::check("correct-horse", &user.password).await);

    Ok(())
}

#[laravel::test]
async fn new_passwords_must_be_strong_and_confirmed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let link = invitation::issue(&user, 72).await?;

    app.put(path(&link))
        .form([("password", "short"), ("password_confirmation", "short")])
        .await
        .assert_invalid(&["password"]);
    app.put(path(&link))
        .form([
            ("password", "correct-horse"),
            ("password_confirmation", "battery-staple"),
        ])
        .await
        .assert_invalid(&["password"]);

    app.assert_database_count("invitations", 1).await;

    Ok(())
}

#[laravel::test]
async fn the_change_password_page_needs_a_login(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/account/password").await.assert_redirect_to("/login");
    app.get("/account/password")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Accounts/EditPassword");

    Ok(())
}

#[laravel::test]
async fn users_change_their_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/account/password")
        .acting_as(&user)
        .form([
            ("current_password", "wrong-password"),
            ("password", "correct-horse"),
            ("password_confirmation", "correct-horse"),
        ])
        .await
        .assert_invalid(&["current_password"]);

    app.put("/account/password")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "correct-horse"),
            ("password_confirmation", "correct-horse"),
        ])
        .await
        .assert_redirect_to("/profile");

    let user = User::find_or_fail(user.id).await?;
    assert!(hash::check("correct-horse", &user.password).await);

    Ok(())
}
