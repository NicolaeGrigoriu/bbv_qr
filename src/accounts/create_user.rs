use laravel::console::{Console, command};
use laravel::model::create;
use laravel::validation::Validate;

use crate::accounts::User;

#[derive(Validate)]
struct NewUser {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, email, unique(User::email))]
    email: String,
}

/// Create a user who can log in.
#[command("user:create")]
async fn create_user(
    /// The user's name.
    #[arg(long)]
    name: Option<String>,
    /// The user's email address.
    #[arg(long)]
    email: Option<String>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let name = match name {
        Some(name) => name,
        None => console.ask("What is the user's name?").required(true).await?,
    };
    let email = match email {
        Some(email) => email,
        None => console.ask("What is their email address?").required(true).await?,
    };
    let user = NewUser {
        name,
        email: email.trim().to_lowercase(),
    };

    user.validate().await?;

    let password = console
        .password("Choose a password")
        .required(true)
        .validate(|password: &String| {
            if password.chars().count() >= 8 {
                Ok(())
            } else {
                Err("Use at least eight characters.")
            }
        })
        .await?;
    let confirmation = console.password("Confirm the password").required(true).await?;

    if password != confirmation {
        console.error("The passwords don't match.");

        return Ok(1);
    }

    create!(User {
        name: &user.name,
        email: &user.email,
        email_verified_at: laravel::now(),
        password: &password,
    })
    .await?;

    console.success(format!("User `{}` created. They can log in now.", user.email));

    Ok(0)
}
