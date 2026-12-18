use laravel::http::client::{self, Request};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

use app::accounts::User;
use app::qr_codes::QrCode;
use app::telegram::api::{Api, Update};
use app::telegram::{bot, link_token};

const CHAT: i64 = 555_001;

fn telegram() -> client::HttpFake {
    client::fake().with("api.telegram.org/*", json!({ "ok": true, "result": true }))
}

fn api() -> Api {
    Api::new("test-token")
}

fn message(chat_id: i64, text: &str) -> Update {
    serde_json::from_value(json!({
        "update_id": 1,
        "message": { "message_id": 10, "chat": { "id": chat_id, "type": "private" }, "text": text },
    }))
    .unwrap()
}

fn button(chat_id: i64, data: &str) -> Update {
    serde_json::from_value(json!({
        "update_id": 2,
        "callback_query": {
            "id": "callback-1",
            "data": data,
            "message": { "message_id": 11, "chat": { "id": chat_id, "type": "private" } },
        },
    }))
    .unwrap()
}

fn sent_text(request: &Request, method: &str, needle: &str) -> bool {
    request.url().ends_with(method)
        && request.data()["text"]
            .as_str()
            .is_some_and(|text| text.contains(needle))
}

#[laravel::test]
async fn connect_telegram_sends_the_user_to_the_bot(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app.post("/telegram/link").acting_as(&user).await;

    let location = response.header("location").unwrap_or_default().to_string();
    assert!(
        location.starts_with("https://t.me/TestBot?start="),
        "unexpected location: {location}"
    );
    app.assert_database_count("telegram_link_tokens", 1).await;

    Ok(())
}

#[laravel::test]
async fn a_link_code_connects_the_chat_once(app: Application) -> laravel::Result<()> {
    let http = telegram();
    let user = User::factory().create().await?;
    let token = link_token::issue(&user).await?;

    bot::handle(&api(), message(CHAT, &format!("/start {token}"))).await?;

    app.assert_database_has("users", json!({ "id": user.id, "telegram_chat_id": CHAT }))
        .await;
    app.assert_database_empty("telegram_link_tokens").await;
    http.assert_sent(|request| sent_text(request, "/sendMessage", &format!("Connected as {}", user.email)));

    bot::handle(&api(), message(CHAT + 1, &format!("/start {token}"))).await?;
    http.assert_sent(|request| sent_text(request, "/sendMessage", "expired or was already used"));

    Ok(())
}

#[laravel::test]
async fn link_codes_expire_after_fifteen_minutes(app: Application) -> laravel::Result<()> {
    let http = telegram();
    let user = User::factory().create().await?;
    let token = link_token::issue(&user).await?;

    app.travel(16.minutes());
    bot::handle(&api(), message(CHAT, &format!("/start {token}"))).await?;

    app.assert_database_has("users", json!({ "id": user.id, "telegram_chat_id": null }))
        .await;
    http.assert_sent(|request| sent_text(request, "/sendMessage", "expired"));

    Ok(())
}

#[laravel::test]
async fn strangers_are_turned_away(app: Application) -> laravel::Result<()> {
    let http = telegram();

    bot::handle(&api(), message(CHAT, "https://example.com")).await?;

    app.assert_database_empty("qr_codes").await;
    http.assert_sent(|request| sent_text(request, "/sendMessage", "This bot is private"));

    Ok(())
}

#[laravel::test]
async fn group_chats_are_ignored(app: Application) -> laravel::Result<()> {
    let http = telegram();
    create!(User::factory() { telegram_chat_id: CHAT }).await?;
    let update: Update = serde_json::from_value(json!({
        "update_id": 3,
        "message": { "message_id": 12, "chat": { "id": CHAT, "type": "group" }, "text": "https://example.com" },
    }))
    .unwrap();

    bot::handle(&api(), update).await?;

    app.assert_database_empty("qr_codes").await;
    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn a_link_becomes_a_private_qr_code(app: Application) -> laravel::Result<()> {
    let http = telegram();
    let user = create!(User::factory() { telegram_chat_id: CHAT }).await?;

    bot::handle(&api(), message(CHAT, "/new https://example.com/menu Spring Flyer")).await?;

    app.assert_database_has(
        "qr_codes",
        json!({ "user_id": user.id, "url": "https://example.com/menu", "label": "Spring Flyer", "is_public": false }),
    )
    .await;
    http.assert_sent(|request| {
        request.url().ends_with("/sendPhoto")
            && request.has_file("photo", "spring-flyer.png")
            && request.data()["caption"] == "Spring Flyer\nhttps://example.com/menu"
    });

    bot::handle(&api(), message(CHAT, "https://example.com/plain")).await?;
    app.assert_database_has("qr_codes", json!({ "url": "https://example.com/plain", "label": null }))
        .await;

    Ok(())
}

#[laravel::test]
async fn invalid_links_are_rejected(app: Application) -> laravel::Result<()> {
    let http = telegram();
    create!(User::factory() { telegram_chat_id: CHAT }).await?;

    for text in ["hello there", "javascript:alert(1)", "/new"] {
        bot::handle(&api(), message(CHAT, text)).await?;
    }

    app.assert_database_empty("qr_codes").await;
    http.assert_sent(|request| sent_text(request, "/sendMessage", "Please send a web link"));

    Ok(())
}

#[laravel::test]
async fn buttons_change_visibility_and_delete(app: Application) -> laravel::Result<()> {
    let http = telegram();
    let user = create!(User::factory() { telegram_chat_id: CHAT }).await?;
    let qr_code = create!(QrCode::factory() { user: &user }).await?;

    bot::handle(&api(), button(CHAT, &format!("public:{}", qr_code.id))).await?;
    app.assert_database_has("qr_codes", json!({ "id": qr_code.id, "is_public": true }))
        .await;
    http.assert_sent(|request| sent_text(request, "/sendMessage", &format!("/qr-codes/{}/image", qr_code.id)));

    bot::handle(&api(), button(CHAT, &format!("private:{}", qr_code.id))).await?;
    app.assert_database_has("qr_codes", json!({ "id": qr_code.id, "is_public": false }))
        .await;

    bot::handle(&api(), button(CHAT, &format!("delete:{}", qr_code.id))).await?;
    app.assert_model_missing(&qr_code).await;

    Ok(())
}

#[laravel::test]
async fn buttons_cannot_touch_other_users_codes(app: Application) -> laravel::Result<()> {
    let http = telegram();
    create!(User::factory() { telegram_chat_id: CHAT }).await?;
    let someone_elses = QrCode::factory().create().await?;

    bot::handle(&api(), button(CHAT, &format!("public:{}", someone_elses.id))).await?;
    bot::handle(&api(), button(CHAT, &format!("delete:{}", someone_elses.id))).await?;

    app.assert_database_has("qr_codes", json!({ "id": someone_elses.id, "is_public": false }))
        .await;
    http.assert_sent(|request| {
        request.url().ends_with("/answerCallbackQuery") && request.data()["text"] == "That QR code no longer exists."
    });

    Ok(())
}

#[laravel::test]
async fn list_shows_only_the_users_codes(_app: Application) -> laravel::Result<()> {
    let http = telegram();
    let user = create!(User::factory() { telegram_chat_id: CHAT }).await?;
    create!(QrCode::factory() { user: &user, url: "https://mine.example", label: None::<String> }).await?;
    create!(QrCode::factory() { url: "https://theirs.example" }).await?;

    bot::handle(&api(), message(CHAT, "/list")).await?;

    let sent: Vec<Value> = http.sent().iter().map(|request| request.data()).collect();
    let text = sent[0]["text"].as_str().unwrap_or_default();
    assert!(text.contains("https://mine.example (private)"), "{text}");
    assert!(!text.contains("theirs.example"), "{text}");

    Ok(())
}

#[laravel::test]
async fn users_can_disconnect_from_the_bot_or_the_website(app: Application) -> laravel::Result<()> {
    let _http = telegram();
    let user = create!(User::factory() { telegram_chat_id: CHAT }).await?;

    bot::handle(&api(), message(CHAT, "/unlink")).await?;
    app.assert_database_has("users", json!({ "id": user.id, "telegram_chat_id": null }))
        .await;

    let user = create!(User::factory() { telegram_chat_id: CHAT + 1 }).await?;
    app.delete("/telegram/link").acting_as(&user).await.assert_redirect();
    app.assert_database_has("users", json!({ "id": user.id, "telegram_chat_id": null }))
        .await;

    Ok(())
}
