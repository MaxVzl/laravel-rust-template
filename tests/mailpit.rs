use laravel::http::client;
use laravel::mail::{self, Message};
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn the_mailpit_mailer_posts_emails_to_its_api(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with("*/api/v1/send", json!({ "ID": "abc123" }));

    mail::mailer("mailpit")
        .to(("taylor@example.com", "Taylor"))
        .send(Message::new().subject("Welcome").html("<p>Hi</p>"))
        .await?;

    http.assert_sent(|request| {
        let data = request.data();
        request.url().ends_with("/api/v1/send")
            && data["To"] == json!([{ "Email": "taylor@example.com", "Name": "Taylor" }])
            && data["Subject"] == "Welcome"
            && data["HTML"] == "<p>Hi</p>"
    });

    Ok(())
}
