use laravel::http::client::{self, Attachment, PendingRequest, Response};
use laravel::prelude::*;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::config::services::TelegramBot;

const POLL_SECONDS: i64 = 25;

#[derive(Debug, Deserialize)]
pub struct Update {
    pub update_id: i64,
    pub message: Option<Message>,
    pub callback_query: Option<CallbackQuery>,
}

#[derive(Debug, Deserialize)]
pub struct Message {
    pub message_id: i64,
    pub chat: Chat,
    pub text: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Chat {
    pub id: i64,
    #[serde(rename = "type")]
    pub kind: String,
}

#[derive(Debug, Deserialize)]
pub struct CallbackQuery {
    pub id: String,
    pub data: Option<String>,
    pub message: Option<Message>,
}

#[derive(Debug, Deserialize)]
pub struct Bot {
    pub username: String,
}

#[derive(Deserialize)]
struct Reply<T> {
    ok: bool,
    result: Option<T>,
    description: Option<String>,
}

/// A minimal Telegram Bot API client...
#[derive(Clone)]
pub struct Api {
    token: String,
}

impl Api {
    pub fn new(token: impl Into<String>) -> Self {
        Self { token: token.into() }
    }

    pub fn from_config() -> Option<Self> {
        laravel::config().section::<TelegramBot>().token().map(Self::new)
    }

    pub async fn me(&self) -> laravel::Result<Bot> {
        self.call("getMe", json!({})).await
    }

    pub async fn updates(&self, offset: i64) -> laravel::Result<Vec<Update>> {
        let response = self
            .request()
            .post("/getUpdates")
            .json(json!({
                "offset": offset,
                "timeout": POLL_SECONDS,
                "allowed_updates": ["message", "callback_query"],
            }))
            .timeout((POLL_SECONDS + 10).seconds())
            .await?;

        result("getUpdates", &response)
    }

    pub async fn send_message(&self, chat_id: i64, text: &str) -> laravel::Result<()> {
        let _: Value = self
            .call(
                "sendMessage",
                json!({ "chat_id": chat_id, "text": text, "link_preview_options": { "is_disabled": true } }),
            )
            .await?;

        Ok(())
    }

    pub async fn send_photo(
        &self,
        chat_id: i64,
        png: Vec<u8>,
        file_name: &str,
        caption: &str,
        keyboard: &Value,
    ) -> laravel::Result<()> {
        let response = self
            .request()
            .post("/sendPhoto")
            .attach("photo", Attachment::from_data(png, file_name.to_string()))
            .form([
                ("chat_id", chat_id.to_string()),
                ("caption", caption.to_string()),
                ("reply_markup", keyboard.to_string()),
            ])
            .await?;

        result::<Value>("sendPhoto", &response).map(drop)
    }

    pub async fn answer_callback(&self, callback_id: &str, text: &str) -> laravel::Result<()> {
        let _: Value = self
            .call(
                "answerCallbackQuery",
                json!({ "callback_query_id": callback_id, "text": text }),
            )
            .await?;

        Ok(())
    }

    pub async fn edit_keyboard(&self, chat_id: i64, message_id: i64, keyboard: &Value) -> laravel::Result<()> {
        let _: Value = self
            .call(
                "editMessageReplyMarkup",
                json!({ "chat_id": chat_id, "message_id": message_id, "reply_markup": keyboard }),
            )
            .await?;

        Ok(())
    }

    async fn call<T: DeserializeOwned>(&self, method: &str, body: Value) -> laravel::Result<T> {
        let response = self.request().post(format!("/{method}")).json(body).await?;

        result(method, &response)
    }

    // The token is part of the URL path, so redact it from logs and error messages...
    fn request(&self) -> PendingRequest {
        client::base_url(format!("https://api.telegram.org/bot{}", self.token)).redact_url()
    }
}

fn result<T: DeserializeOwned>(method: &str, response: &Response) -> laravel::Result<T> {
    let reply: Reply<T> = response.json()?;

    match (reply.ok, reply.result) {
        (true, Some(result)) => Ok(result),
        _ => Err(laravel::Error::msg(format!(
            "Telegram `{method}` failed: {}",
            reply
                .description
                .unwrap_or_else(|| format!("HTTP {}", response.status()))
        ))),
    }
}
