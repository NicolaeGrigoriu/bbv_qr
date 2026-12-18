use laravel::db::seeder;
use laravel::model::create;

use crate::models::{QrCode, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let user = create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    QrCode::factory().count(3).for_(QrCode::user, &user).create().await?;

    Ok(())
}
