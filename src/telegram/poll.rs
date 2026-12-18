use laravel::console::{Console, command};
use laravel::prelude::*;
use laravel::task;

use crate::telegram::api::Api;
use crate::telegram::bot;

/// Answer Telegram messages until stopped (long polling).
#[command("telegram:poll", long_running)]
async fn poll(console: &mut Console) -> laravel::Result<u8> {
    let Some(api) = Api::from_config() else {
        console.error("Set TELEGRAM_BOT_TOKEN in .env to run the Telegram bot.");

        return Ok(1);
    };

    let bot = api.me().await?;
    console.info(format!(
        "Answering messages as @{}. Press Ctrl+C to stop.",
        bot.username
    ));

    let shutdown = console.trap_shutdown()?;
    let mut offset = 0;

    loop {
        let updates = task::select! {
            updates = api.updates(offset) => updates,
            _ = shutdown.wait() => return Ok(0),
        };

        let updates = match updates {
            Ok(updates) => updates,
            Err(error) => {
                tracing::warn!(%error, "couldn't fetch Telegram updates; retrying in 5 seconds");
                task::sleep(5.seconds()).await;
                continue;
            }
        };

        for update in updates {
            offset = update.update_id + 1;

            if let Err(error) = bot::handle(&api, update).await {
                tracing::error!(%error, "couldn't handle a Telegram update");
            }
        }
    }
}
