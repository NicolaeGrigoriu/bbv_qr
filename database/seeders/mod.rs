use laravel::db::seeder;
use laravel::model::create;

use crate::accounts::User;
use crate::qr_codes::QrCode;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let user = create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    QrCode::factory().count(2).for_(QrCode::user, &user).create().await?;
    create!(QrCode::factory() {
        user: &user,
        is_public: true,
    })
    .await?;

    Ok(())
}
