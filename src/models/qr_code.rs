use std::io::Cursor;

use image::{ImageFormat, Luma};
use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use qrcode::{EcLevel, QrCode as Matrix};

use crate::models::User;

#[model]
pub struct QrCode {
    pub id: u64,
    pub user_id: u64,
    pub url: String,
    pub label: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl QrCode {
    pub fn png(&self) -> laravel::Result<Vec<u8>> {
        let image = Matrix::with_error_correction_level(&self.url, EcLevel::M)?
            .render::<Luma<u8>>()
            .min_dimensions(512, 512)
            .build();

        let mut png = Vec::new();
        image.write_to(&mut Cursor::new(&mut png), ImageFormat::Png)?;

        Ok(png)
    }

    pub fn file_name(&self) -> String {
        let stem = self
            .label
            .as_deref()
            .map(slug)
            .filter(|slug| !slug.is_empty())
            .unwrap_or_else(|| format!("qr-{}", self.id));

        format!("{stem}.png")
    }
}

fn slug(text: &str) -> String {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_ascii_lowercase)
        .collect::<Vec<_>>()
        .join("-")
}

pub struct QrCodePolicy;

// Other users' QR codes answer 404 so their existence isn't revealed...
#[policy]
impl QrCodePolicy {
    pub fn view(user: &User, qr_code: &QrCode) -> Access {
        owner_only(user, qr_code)
    }

    pub fn delete(user: &User, qr_code: &QrCode) -> Access {
        owner_only(user, qr_code)
    }
}

fn owner_only(user: &User, qr_code: &QrCode) -> Access {
    if user.id == qr_code.user_id {
        Access::allow()
    } else {
        Access::deny_as_not_found()
    }
}

#[factory(QrCode)]
pub struct QrCodeFactory;

impl QrCodeFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<QrCode> {
        create!(QrCode {
            user: User::factory(),
            url: fake.url(),
            label: fake.words(2),
        })
    }
}
