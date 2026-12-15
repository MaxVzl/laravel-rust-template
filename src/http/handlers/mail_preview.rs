use laravel::auth::{ResetPasswordEmail, VerificationEmail};
use laravel::mail::{self, Email};
use laravel::prelude::*;
use laravel::view::Html;

const MAILS: [&str; 2] = ["reset-password", "verify-email"];

pub async fn index() -> Html {
    let links: String = MAILS
        .iter()
        .map(|mail| format!(r#"<li><a href="/mail-preview/{mail}">{mail}</a></li>"#))
        .collect();

    Html::raw(format!("<h1>Mail preview</h1><ul>{links}</ul>"))
}

pub async fn show(Params(mail): Params<String>) -> laravel::Result<Email> {
    let url = format!("{}/mail-preview", laravel::config().app.url.trim_end_matches('/'));

    match mail.as_str() {
        "reset-password" => mail::render(ResetPasswordEmail {
            url,
            token: "preview".into(),
        }),
        "verify-email" => mail::render(VerificationEmail { url }),
        _ => Err(laravel::abort(404)),
    }
}
