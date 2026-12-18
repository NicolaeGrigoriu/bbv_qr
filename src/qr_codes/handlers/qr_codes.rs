use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::accounts::User;
use crate::qr_codes::handlers::profile;
use crate::qr_codes::{QrCode, QrCodePolicy};

#[laravel::input(fills = QrCode)]
#[validate(authenticated)]
pub struct NewQrCode {
    #[validate(required, url, max_length(2048))]
    pub url: String,
    #[validate(max_length(100))]
    pub label: Option<String>,
    #[serde(default)]
    pub is_public: bool,
}

pub async fn create() -> Page {
    inertia::render("QrCodes/Create", props! {})
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewQrCode>,
) -> laravel::Result<Redirect> {
    create!(QrCode { user: &user, ..input }).await?;

    inertia::flash("toast", "QR code created.")?;

    Ok(redirect!(profile::show))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, qr_code: QrCode) -> laravel::Result<Redirect> {
    user.authorize(QrCodePolicy::delete, &qr_code).await?;

    qr_code.delete().await?;

    inertia::flash("toast", "QR code deleted.")?;

    Ok(redirect!(profile::show))
}
