use laravel::db;
use laravel::testing::prelude::*;

use app::models::User;
use app::models::two_factor::{self, TEST_TWO_FACTOR_SECRET};

#[laravel::test]
async fn recovery_codes_have_the_fortify_shape(_app: Application) {
    let codes = two_factor::generate_recovery_codes();

    assert_eq!(codes.len(), 8);
    for code in &codes {
        let (left, right) = code.split_once('-').expect("a dash separates the halves");
        for half in [left, right] {
            assert_eq!(half.len(), 10);
            assert!(half.chars().all(|c| c.is_ascii_alphanumeric()));
        }
    }
    let mut unique = codes.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), 8);
}

#[laravel::test]
async fn the_current_code_is_accepted_once(_app: Application) -> laravel::Result<()> {
    let code = two_factor::current_code(TEST_TWO_FACTOR_SECRET);

    assert!(two_factor::verify_code(1, TEST_TWO_FACTOR_SECRET, &code).await?);
    assert!(!two_factor::verify_code(1, TEST_TWO_FACTOR_SECRET, &code).await?);

    Ok(())
}

#[laravel::test]
async fn a_wrong_code_is_rejected(app: Application) -> laravel::Result<()> {
    // Stand on the middle step so the codes of steps -1, 0 and +1 are all known.
    let previous = two_factor::current_code(TEST_TWO_FACTOR_SECRET);
    app.travel(30.seconds());
    let current = two_factor::current_code(TEST_TWO_FACTOR_SECRET);
    app.travel(30.seconds());
    let next = two_factor::current_code(TEST_TWO_FACTOR_SECRET);
    app.travel_back();
    app.travel(30.seconds());

    let wrong = (0..1_000_000)
        .map(|n| format!("{n:06}"))
        .find(|code| ![&previous, &current, &next].contains(&code))
        .unwrap();

    assert!(!two_factor::verify_code(1, TEST_TWO_FACTOR_SECRET, &wrong).await?);
    assert!(!two_factor::verify_code(1, TEST_TWO_FACTOR_SECRET, "abcdef").await?);
    assert!(!two_factor::verify_code(1, TEST_TWO_FACTOR_SECRET, "").await?);

    Ok(())
}

#[laravel::test]
async fn a_code_from_the_previous_step_is_accepted(app: Application) -> laravel::Result<()> {
    let code = two_factor::current_code(TEST_TWO_FACTOR_SECRET);

    app.travel(30.seconds());

    assert!(two_factor::verify_code(1, TEST_TWO_FACTOR_SECRET, &code).await?);

    Ok(())
}

#[laravel::test]
async fn a_code_from_two_steps_ago_is_rejected(app: Application) -> laravel::Result<()> {
    let code = two_factor::current_code(TEST_TWO_FACTOR_SECRET);

    app.travel(61.seconds());

    assert!(!two_factor::verify_code(1, TEST_TWO_FACTOR_SECRET, &code).await?);

    Ok(())
}

#[laravel::test]
async fn the_secret_is_encrypted_at_rest(_app: Application) -> laravel::Result<()> {
    let user = User::factory().with_two_factor().create().await?;

    let stored: String = db::query!("SELECT two_factor_secret FROM users WHERE id = {user.id}")
        .scalar::<String>()
        .await?
        .expect("the user row exists");

    assert_ne!(stored, TEST_TWO_FACTOR_SECRET);
    assert_eq!(
        user.two_factor_secret.as_deref().map(String::as_str),
        Some(TEST_TWO_FACTOR_SECRET)
    );

    Ok(())
}

#[laravel::test]
async fn the_otpauth_url_and_qr_code_describe_the_account(_app: Application) -> laravel::Result<()> {
    let url = two_factor::otpauth_url(TEST_TWO_FACTOR_SECRET, "jane@example.com")?;

    assert!(url.starts_with("otpauth://totp/"));
    assert!(url.contains("secret=JBSWY3DPEHPK3PXPJBSWY3DPEHPK3PXP"));
    assert!(url.contains("jane%40example.com") || url.contains("jane@example.com"));

    let svg = two_factor::qr_code_svg(&url);
    assert!(svg.starts_with("<svg"));
    assert!(svg.contains(r#"width="192""#));

    Ok(())
}
