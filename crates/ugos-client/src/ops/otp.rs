//! Two-factor authentication of the account that is logged in.
//!
//! The web UI of UGOS lets an account switch on an authenticator app for
//! itself, and only for itself: the steps work on the session's own account.
//! An administrator can switch it off for others
//! ([`crate::ops::policy::disable_otp`]) but not on.
//!
//! The sequence is the one of the account settings app. `otp/generate` hands
//! out a secret that is not active yet and needs the password of the account,
//! `otp/enable` takes a code made from that secret as proof that an app holds
//! it, and `otp/start` makes the second factor count from the next login on.

use std::fmt;

use serde::Deserialize;
use serde_json::{Value, json};

use crate::client::UgosClient;
use crate::error::{Result, UgosError};
use crate::totp;

/// What `otp/generate` hands out. The secret is not active until
/// [`enable`] has run.
#[derive(Clone, Deserialize)]
pub struct OtpSetup {
    /// Account label for the authenticator app, such as `name@nas`.
    pub account: String,
    /// Issuer label for the authenticator app.
    #[serde(default)]
    pub issuer: String,
    /// The TOTP secret, base32. Treat it like a password.
    pub secret: String,
}

impl fmt::Debug for OtpSetup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OtpSetup")
            .field("account", &self.account)
            .field("issuer", &self.issuer)
            .field("secret", &"<redacted>")
            .finish()
    }
}

impl OtpSetup {
    /// The `otpauth://totp/` URI an authenticator app imports, and the form
    /// `UGOS_OTP_SECRET` takes as well.
    #[must_use]
    pub fn uri(&self) -> String {
        let issuer = if self.issuer.is_empty() {
            "UGOS"
        } else {
            &self.issuer
        };
        format!(
            "otpauth://totp/{}:{}?secret={}&issuer={}",
            percent_encode(issuer),
            percent_encode(&self.account),
            percent_encode(&self.secret),
            percent_encode(issuer),
        )
    }
}

/// Encode everything but the unreserved characters of RFC 3986.
fn percent_encode(text: &str) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

/// Whether the account that is logged in has a second factor.
///
/// # Errors
///
/// Returns the appropriate [`UgosError`] on failure.
pub async fn is_enabled(client: &UgosClient) -> Result<bool> {
    let v: Value = client.get("otp/status").await?;
    Ok(v["status"].as_i64().is_some_and(|s| s != 0))
}

/// Ask UGOS for a new secret. It needs the password of the account, which the
/// client already holds from the login.
///
/// A secret asked for and never confirmed does no harm: it is not active.
///
/// # Errors
///
/// Returns the appropriate [`UgosError`] on failure.
pub async fn begin(client: &UgosClient) -> Result<OtpSetup> {
    let setup: OtpSetup = client.get_confirmed("otp/generate").await?;
    if setup.secret.is_empty() {
        return Err(UgosError::Encryption(
            "UGOS handed out an empty second-factor secret".into(),
        ));
    }
    Ok(setup)
}

/// Prove with `code` that an app holds the secret from [`begin`], and switch
/// the second factor on. Reads the state back.
///
/// # Errors
///
/// Returns the appropriate [`UgosError`] on failure, and an error when UGOS
/// answered yes but the account still shows no second factor.
pub async fn enable(client: &UgosClient, code: &str) -> Result<()> {
    let code = code.trim();
    if code.len() < 6 || !code.bytes().all(|b| b.is_ascii_digit()) {
        refuse!("a code is the six digits the app shows");
    }
    let _: Value = client
        .post(
            "otp/enable",
            &json!({
                "code": code,
                "system": "ugos-cli",
                "client_type": "pc",
                "dev_name": "ugos-cli",
            }),
        )
        .await?;
    let _: Value = client.get("otp/start").await?;
    if !is_enabled(client).await? {
        return Err(UgosError::Encryption(
            "UGOS said yes but the account shows no second factor".into(),
        ));
    }
    Ok(())
}

/// Switch the second factor on without an app at hand: ask for a secret, put
/// it in a new file, make the code from it here and confirm.
///
/// The file comes first, so that a failure after the switch cannot leave an
/// account whose secret nobody has. It is readable by the owner only and never
/// replaces an existing file. It is removed again when UGOS refuses the code.
///
/// # Errors
///
/// Refuses an account that already has a second factor, and returns the
/// appropriate [`UgosError`] on failure.
pub async fn enable_to_file(client: &UgosClient, path: &std::path::Path) -> Result<()> {
    if is_enabled(client).await? {
        refuse!("this account already has a second factor");
    }
    let setup = begin(client).await?;
    write_setup(path, &setup)?;
    let code = own_code(&setup)?;
    if let Err(e) = enable(client, &code).await {
        let _ = std::fs::remove_file(path);
        return Err(e);
    }
    Ok(())
}

/// Write the `otpauth://` URI of a setup to a new file.
///
/// # Errors
///
/// Returns [`UgosError::Refused`] when the file exists or cannot be made.
pub fn write_setup(path: &std::path::Path, setup: &OtpSetup) -> Result<()> {
    use std::io::Write as _;
    let mut opts = std::fs::OpenOptions::new();
    let _ = opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        let _ = opts.mode(0o600);
    }
    let mut file = opts
        .open(path)
        .map_err(|e| UgosError::Refused(format!("cannot create {}: {e}", path.display())))?;
    writeln!(file, "{}", setup.uri())
        .map_err(|e| UgosError::Refused(format!("cannot write {}: {e}", path.display())))
}

/// The code for the current moment from a setup's secret.
///
/// # Errors
///
/// Returns [`UgosError::InvalidOtpSecret`] if the secret is no base32.
pub fn own_code(setup: &OtpSetup) -> Result<String> {
    code_at(setup, totp::unix_now()?)
}

/// The code for a given moment, in Unix seconds.
fn code_at(setup: &OtpSetup, unix_time: u64) -> Result<String> {
    let parsed = totp::parse_secret(&setup.secret).map_err(UgosError::InvalidOtpSecret)?;
    Ok(totp::code_at(&parsed, unix_time))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::{OtpSetup, code_at, percent_encode};

    fn setup() -> OtpSetup {
        OtpSetup {
            account: "name@nas".into(),
            issuer: "UGREEN NAS".into(),
            secret: crate::totp::RFC6238_SHA1_SECRET_BASE32.into(),
        }
    }

    #[test]
    fn the_uri_encodes_the_labels() {
        let expected = format!(
            "otpauth://totp/UGREEN%20NAS:name%40nas?secret={}&issuer=UGREEN%20NAS",
            crate::totp::RFC6238_SHA1_SECRET_BASE32
        );
        assert_eq!(setup().uri(), expected);
    }

    #[test]
    fn a_missing_issuer_becomes_ugos() {
        let mut s = setup();
        s.issuer.clear();
        assert!(s.uri().starts_with("otpauth://totp/UGOS:"));
    }

    #[test]
    fn the_secret_is_not_in_the_debug_output() {
        let shown = format!("{:?}", setup());
        assert!(!shown.contains(crate::totp::RFC6238_SHA1_SECRET_BASE32));
        assert!(shown.contains("redacted"));
    }

    #[test]
    fn the_own_code_follows_rfc_6238() {
        // RFC 6238 appendix B, SHA-1, T = 59 s: 94287082 with 8 digits, so
        // the 6 digit code is its last six digits.
        assert_eq!(code_at(&setup(), 59).unwrap(), "287082");
    }

    #[test]
    fn unreserved_characters_stay() {
        assert_eq!(percent_encode("aZ09-._~"), "aZ09-._~");
        assert_eq!(percent_encode("a b"), "a%20b");
    }
}
