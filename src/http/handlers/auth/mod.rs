pub mod email_verification;
pub mod password_confirmation;
pub mod password_reset;
pub mod registration;
pub mod session;
pub mod two_factor_challenge;

/// Client-side hint shared by every form that sets a new password.
pub const PASSWORD_RULES: &str = "minlength: 8;";
