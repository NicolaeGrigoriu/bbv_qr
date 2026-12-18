use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct TelegramBot {
    #[env("TELEGRAM_BOT_TOKEN")]
    pub token: Option<String>,
    #[env("TELEGRAM_BOT_USERNAME")]
    pub username: Option<String>,
}

impl TelegramBot {
    pub fn token(&self) -> Option<&str> {
        self.token.as_deref().filter(|token| !token.is_empty())
    }

    pub fn username(&self) -> Option<&str> {
        self.username.as_deref().filter(|username| !username.is_empty())
    }
}
