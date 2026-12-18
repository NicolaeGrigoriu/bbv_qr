use crate::accounts::User;
use crate::qr_codes::render;
use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct QrCode {
    pub id: u64,
    pub user_id: u64,
    pub url: String,
    pub label: Option<String>,
    #[default]
    pub is_public: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl QrCode {
    pub fn png(&self) -> laravel::Result<Vec<u8>> {
        render::png(self)
    }

    pub fn file_name(&self) -> String {
        render::file_name(self)
    }
}

pub struct QrCodePolicy;

// Codes the user may not see answer 404 so their existence isn't revealed...
#[policy]
impl QrCodePolicy {
    pub fn view(user: Option<&User>, qr_code: &QrCode) -> Access {
        match user {
            _ if qr_code.is_public => Access::allow(),
            Some(user) => owner_only(user, qr_code),
            None => Access::deny_as_not_found(),
        }
    }

    pub fn update(user: &User, qr_code: &QrCode) -> Access {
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
