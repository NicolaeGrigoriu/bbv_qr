use laravel::console::{Console, command};
use laravel::model::create;
use laravel::validation::Validate;

use crate::accounts::{User, invitation};

#[derive(Validate)]
struct NewUser {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, email, unique(User::email))]
    email: String,
}

/// Create a user and print a one-time link where they set their password.
#[command("user:create")]
async fn create_user(
    /// The user's name.
    #[arg(long)]
    name: Option<String>,
    /// The user's email address.
    #[arg(long)]
    email: Option<String>,
    /// How many hours the link stays valid.
    #[arg(long, default_value_t = 72, value_parser = clap_hours())]
    hours: i64,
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
    let new_user = NewUser {
        name,
        email: email.trim().to_lowercase(),
    };

    new_user.validate().await?;

    // Nobody knows this password; the user chooses their own through the link...
    let user = create!(User {
        name: &new_user.name,
        email: &new_user.email,
        email_verified_at: laravel::now(),
        password: laravel::str::random(64),
    })
    .await?;

    let link = invitation::issue(&user, hours).await?;

    console.success(format!("User `{}` created.", user.email));
    print_link(console, &link, hours);

    Ok(0)
}

/// Print a new one-time password link for an existing user, replacing any earlier link.
#[command("user:invite")]
async fn invite_user(
    /// The user's email address.
    #[arg(long)]
    email: String,
    /// How many hours the link stays valid.
    #[arg(long, default_value_t = 72, value_parser = clap_hours())]
    hours: i64,
    console: &mut Console,
) -> laravel::Result<u8> {
    let email = email.trim().to_lowercase();
    let Some(user) = User::query().filter(User::email.eq(&email)).first().await? else {
        console.error(format!("No user has the email `{email}`."));

        return Ok(1);
    };

    let link = invitation::issue(&user, hours).await?;

    print_link(console, &link, hours);

    Ok(0)
}

fn print_link(console: &mut Console, link: &str, hours: i64) {
    console.info(format!(
        "Send them this one-time link to set their password (valid for {hours} hours):"
    ));
    console.new_line();
    console.line(link);
    console.new_line();
}

fn clap_hours() -> laravel::console::clap::builder::RangedI64ValueParser<i64> {
    laravel::console::clap::value_parser!(i64).range(1..=24 * 30)
}
