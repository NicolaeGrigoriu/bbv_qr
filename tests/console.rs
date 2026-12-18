use laravel::hash;
use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::User;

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
