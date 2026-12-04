use laravel::cache;
use laravel::prelude::*;
use qrcode::QrCode;
use qrcode::render::svg;
use totp_rs::{Algorithm, Builder, Secret, Totp};

/// A valid base32 secret for factories and tests.
pub const TEST_TWO_FACTOR_SECRET: &str = "JBSWY3DPEHPK3PXPJBSWY3DPEHPK3PXP";

const RECOVERY_CODE_COUNT: usize = 8;
const STEP_SECONDS: u64 = 30;

/// A 160-bit secret, base32 encoded.
pub fn generate_secret() -> String {
    Secret::generate().to_base32()
}

pub fn generate_recovery_codes() -> Vec<String> {
    (0..RECOVERY_CODE_COUNT).map(|_| generate_recovery_code()).collect()
}

pub fn generate_recovery_code() -> String {
    format!("{}-{}", laravel::str::random(10), laravel::str::random(10))
}

pub fn otpauth_url(secret: &str, email: &str) -> laravel::Result<String> {
    let issuer = laravel::config().app.name.clone();

    Ok(totp(secret, email, Some(issuer))?.to_url()?)
}

/// The QR code of an otpauth URL as a standalone 192 px `<svg>`.
pub fn qr_code_svg(url: &str) -> String {
    let code = QrCode::new(url.as_bytes()).expect("an otpauth URL fits in a QR code");
    let width = code.width() + 8; // the quiet zone adds 4 modules on each side
    let svg = code.render::<svg::Color>().module_dimensions(1, 1).build();

    // Scale the 1 px modules to 192 px through the viewBox, and drop the XML prolog so the markup inlines in HTML.
    let size = format!(r#"width="{width}" height="{width}""#);
    let svg = svg.replacen(&size, r#"width="192" height="192""#, 1);

    match svg.find("<svg") {
        Some(start) => svg[start..].to_owned(),
        None => svg,
    }
}

/// Accepts the code of the current step or of the step before or after it, once per step.
pub async fn verify_code(user_id: u64, secret: &str, code: &str) -> laravel::Result<bool> {
    let Some(step) = totp(secret, "", None)?.check(code, unix_time()) else {
        return Ok(false);
    };

    cache::add(&format!("two-factor:{user_id}:{step}"), true, 2.minutes()).await
}

/// The code of the current step, read from the application clock.
pub fn current_code(secret: &str) -> String {
    totp(secret, "", None)
        .expect("the secret is valid base32")
        .generate(unix_time())
        .to_string()
}

fn totp(secret: &str, account: &str, issuer: Option<String>) -> laravel::Result<Totp> {
    let secret = Secret::try_from_base32(secret).map_err(|error| laravel::Error::msg(error.to_string()))?;

    Ok(Builder::new()
        .with_algorithm(Algorithm::SHA1)
        .with_digits(6)
        .with_skew(1)
        .with_step_duration(STEP_SECONDS)
        .with_secret(secret)
        .with_account_name(account)
        .with_issuer(issuer)
        .build()?)
}

fn unix_time() -> u64 {
    laravel::now().timestamp().as_second().max(0) as u64
}
