use laravel::model::{Fill, create, update};
use laravel::prelude::*;
use laravel::validation::Validate;
use serde_json::{Value, json};

use crate::accounts::User;
use crate::qr_codes::{QrCode, QrCodePolicy};
use crate::telegram::api::{Api, CallbackQuery, Message, Update};
use crate::telegram::link_token;

const PRIVATE: &str = "This bot is private. Log in to the website, open your profile and click \"Connect Telegram\".";

const HELP: &str = "Send me a link and I'll turn it into a QR code.\n\n\
    /new <url> <label> – QR code with a label\n\
    /list – your latest QR codes\n\
    /unlink – disconnect this chat from your account\n\
    /help – this message\n\n\
    New QR codes are private; use the button under a code to make it public.";

#[derive(Validate, Fill)]
#[fills(QrCode)]
struct NewQrCode {
    #[validate(required, url, max_length(2048))]
    url: String,
    #[validate(max_length(100))]
    label: Option<String>,
}

pub async fn handle(api: &Api, update: Update) -> laravel::Result<()> {
    if let Some(message) = update.message {
        return on_message(api, message).await;
    }

    if let Some(callback) = update.callback_query {
        return on_callback(api, callback).await;
    }

    Ok(())
}

async fn on_message(api: &Api, message: Message) -> laravel::Result<()> {
    if message.chat.kind != "private" {
        return Ok(());
    }

    let chat_id = message.chat.id;
    let text = message.text.unwrap_or_default();
    let (command, argument) = parse(&text);

    if command == Some("/start") && !argument.is_empty() {
        return link(api, chat_id, argument).await;
    }

    let Some(user) = linked_user(chat_id).await? else {
        return api.send_message(chat_id, PRIVATE).await;
    };

    match command {
        None => create_qr_code(api, chat_id, &user, argument).await,
        Some("/new") => create_qr_code(api, chat_id, &user, argument).await,
        Some("/list") => list(api, chat_id, &user).await,
        Some("/unlink") => unlink(api, chat_id, user).await,
        Some(_) => api.send_message(chat_id, HELP).await,
    }
}

async fn on_callback(api: &Api, callback: CallbackQuery) -> laravel::Result<()> {
    let Some(message) = callback.message else {
        return api.answer_callback(&callback.id, "This message is too old.").await;
    };
    let chat_id = message.chat.id;

    let Some(user) = linked_user(chat_id).await? else {
        return api.answer_callback(&callback.id, "This bot is private.").await;
    };

    let Some((action, mut qr_code)) = owned_qr_code(&user, callback.data.as_deref()).await? else {
        return api
            .answer_callback(&callback.id, "That QR code no longer exists.")
            .await;
    };

    match action {
        Action::Visibility(is_public) => {
            update!(qr_code { is_public }).await?;
            api.edit_keyboard(chat_id, message.message_id, &keyboard(&qr_code))
                .await?;
            api.answer_callback(&callback.id, if is_public { "Now public." } else { "Now private." })
                .await?;

            if is_public {
                api.send_message(chat_id, &format!("Public image link:\n{}", image_link(&qr_code)))
                    .await?;
            }

            Ok(())
        }
        Action::Delete => {
            qr_code.delete().await?;
            api.edit_keyboard(chat_id, message.message_id, &json!({ "inline_keyboard": [] }))
                .await?;
            api.answer_callback(&callback.id, "Deleted.").await
        }
    }
}

async fn link(api: &Api, chat_id: i64, token: &str) -> laravel::Result<()> {
    let Some(mut user) = link_token::redeem(token).await? else {
        return api
            .send_message(
                chat_id,
                "This link has expired or was already used. Open your profile and click \"Connect Telegram\" again.",
            )
            .await;
    };

    if let Some(mut previous) = linked_user(chat_id).await? {
        update!(previous {
            telegram_chat_id: None::<i64>
        })
        .await?;
    }
    update!(user {
        telegram_chat_id: chat_id
    })
    .await?;

    api.send_message(chat_id, &format!("Connected as {}.\n\n{HELP}", user.email))
        .await
}

async fn create_qr_code(api: &Api, chat_id: i64, user: &User, text: &str) -> laravel::Result<()> {
    let (url, label) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
    let label = label.trim();
    let input = NewQrCode {
        url: url.to_string(),
        label: (!label.is_empty()).then(|| label.to_string()),
    };

    if input.validate().await.is_err() {
        return api
            .send_message(
                chat_id,
                "Please send a web link starting with http:// or https:// (up to 2048 characters), \
                 optionally followed by a label of up to 100 characters.",
            )
            .await;
    }

    let qr_code = create!(QrCode { user, ..input }).await?;

    api.send_photo(
        chat_id,
        qr_code.png()?,
        &qr_code.file_name(),
        &caption(&qr_code),
        &keyboard(&qr_code),
    )
    .await
}

async fn list(api: &Api, chat_id: i64, user: &User) -> laravel::Result<()> {
    let qr_codes = QrCode::query()
        .filter(QrCode::user_id.eq(user.id))
        .latest(QrCode::created_at)
        .order_by(QrCode::id.desc())
        .limit(10)
        .get()
        .await?;

    if qr_codes.is_empty() {
        return api
            .send_message(chat_id, "You have no QR codes yet. Send me a link to create one.")
            .await;
    }

    let lines: Vec<String> = qr_codes
        .iter()
        .map(|qr_code| {
            let visibility = if qr_code.is_public { "public" } else { "private" };
            match &qr_code.label {
                Some(label) => format!("• {label} — {} ({visibility})", truncate(&qr_code.url, 200)),
                None => format!("• {} ({visibility})", truncate(&qr_code.url, 200)),
            }
        })
        .collect();

    api.send_message(chat_id, &format!("Your latest QR codes:\n\n{}", lines.join("\n")))
        .await
}

async fn unlink(api: &Api, chat_id: i64, mut user: User) -> laravel::Result<()> {
    update!(user {
        telegram_chat_id: None::<i64>
    })
    .await?;

    api.send_message(chat_id, "Disconnected. Your QR codes are still on the website.")
        .await
}

enum Action {
    Visibility(bool),
    Delete,
}

async fn owned_qr_code(user: &User, data: Option<&str>) -> laravel::Result<Option<(Action, QrCode)>> {
    let Some((action, id)) = data.and_then(|data| data.split_once(':')) else {
        return Ok(None);
    };
    let action = match action {
        "public" => Action::Visibility(true),
        "private" => Action::Visibility(false),
        "delete" => Action::Delete,
        _ => return Ok(None),
    };
    let Ok(id) = id.parse::<u64>() else {
        return Ok(None);
    };
    let Some(qr_code) = QrCode::find(id).await? else {
        return Ok(None);
    };

    if !user.can(QrCodePolicy::update, &qr_code).await? {
        return Ok(None);
    }

    Ok(Some((action, qr_code)))
}

async fn linked_user(chat_id: i64) -> laravel::Result<Option<User>> {
    User::query().filter(User::telegram_chat_id.eq(chat_id)).first().await
}

/// Splits "/command@BotName argument" into the command and its trimmed argument...
fn parse(text: &str) -> (Option<&str>, &str) {
    let text = text.trim();

    if !text.starts_with('/') {
        return (None, text);
    }

    let (command, argument) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
    let command = command.split('@').next().unwrap_or(command);

    (Some(command), argument.trim())
}

fn keyboard(qr_code: &QrCode) -> Value {
    let (text, action) = if qr_code.is_public {
        ("Make private", "private")
    } else {
        ("Make public", "public")
    };

    json!({
        "inline_keyboard": [[
            { "text": text, "callback_data": format!("{action}:{}", qr_code.id) },
            { "text": "Delete", "callback_data": format!("delete:{}", qr_code.id) },
        ]]
    })
}

fn caption(qr_code: &QrCode) -> String {
    let url = truncate(&qr_code.url, 900);

    match &qr_code.label {
        Some(label) => format!("{label}\n{url}"),
        None => url,
    }
}

fn image_link(qr_code: &QrCode) -> String {
    format!(
        "{}/qr-codes/{}/image",
        laravel::config().app.url.as_str().trim_end_matches('/'),
        qr_code.id
    )
}

fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }

    let mut short: String = text.chars().take(max - 1).collect();
    short.push('…');
    short
}
