use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::accounts::{User, invitation};
use crate::routes::web::home;

#[laravel::input]
#[validate(anyone)]
pub struct SetPassword {
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn show(Params(token): Params<String>) -> laravel::Result<Page> {
    let Some(user) = invitation::find_user(&token).await? else {
        return Ok(expired());
    };

    Ok(inertia::render(
        "Accounts/SetPassword",
        props! { "token" => token, "name" => user.name, "email" => user.email },
    ))
}

pub async fn update(
    auth: Auth<User>,
    Params(token): Params<String>,
    Valid(form): Valid<SetPassword>,
) -> laravel::Result<Response> {
    let Some(mut user) = invitation::find_user(&token).await? else {
        return Ok(expired().into_response());
    };

    update!(user {
        password: &form.password
    })
    .await?;
    invitation::forget(&user).await?;
    auth.login(&user).await?;

    inertia::flash("toast", "Welcome! Your password is set.")?;

    Ok(redirect!(home).into_response())
}

fn expired() -> Page {
    inertia::render("Accounts/InvitationExpired", props! {})
}
