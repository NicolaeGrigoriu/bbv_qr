use laravel::http::Download;
use laravel::prelude::*;

use crate::models::{QrCode, QrCodePolicy, User};

pub async fn show(Authenticated(user): Authenticated<User>, qr_code: QrCode) -> laravel::Result<Download> {
    user.authorize(QrCodePolicy::view, &qr_code).await?;

    Ok(Download::new(qr_code.file_name(), qr_code.png()?))
}
