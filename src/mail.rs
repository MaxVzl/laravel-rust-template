use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use laravel::http::client;
use laravel::mail::{Address, Email, SentMessage, Transport};
use serde::Deserialize;
use serde_json::{Map, Value, json};

/// Sends email to a local Mailpit inbox through its HTTP API, since Laravel for Rust has no SMTP transport.
pub struct MailpitTransport {
    pub url: String,
}

#[derive(Deserialize)]
struct Accepted {
    #[serde(rename = "ID")]
    id: String,
}

impl Transport for MailpitTransport {
    async fn send(&self, email: &Email) -> laravel::Result<SentMessage> {
        let mut attachments = Vec::with_capacity(email.attachments().len());
        for attachment in email.attachments() {
            attachments.push(json!({
                "Content": STANDARD.encode(attachment.bytes().await?),
                "Filename": attachment.file_name(),
                "ContentType": attachment.mime_type(),
                "ContentID": attachment.content_id().unwrap_or_default(),
            }));
        }

        let accepted: Accepted = client::post(format!("{}/api/v1/send", self.url.trim_end_matches('/')))
            .json(json!({
                "From": address(email.from()),
                "To": addresses(email.to()),
                "Cc": addresses(email.cc()),
                "Bcc": email.bcc().iter().map(Address::email).collect::<Vec<_>>(),
                "ReplyTo": addresses(email.reply_to()),
                "Subject": email.subject(),
                "HTML": email.html().unwrap_or_default(),
                "Text": email.text().unwrap_or_default(),
                "Headers": email.headers().iter().map(|(name, value)| (name.clone(), value.clone().into())).collect::<Map<_, _>>(),
                "Tags": email.tags().iter().map(|(name, value)| format!("{name}:{value}")).collect::<Vec<_>>(),
                "Attachments": attachments,
            }))
            .ensure_successful()
            .await?
            .json()?;

        Ok(SentMessage::new(accepted.id))
    }
}

fn address(address: &Address) -> Value {
    json!({ "Email": address.email(), "Name": address.name().unwrap_or_default() })
}

fn addresses(addresses: &[Address]) -> Vec<Value> {
    addresses.iter().map(address).collect()
}
