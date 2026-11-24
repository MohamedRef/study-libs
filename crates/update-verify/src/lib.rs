//! Verify signed update documents before reading their product-defined format.

pub mod bundle;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use ed25519_dalek::{Signature, Verifier};
use serde::Deserialize;
use serde::de::DeserializeOwned;

pub use ed25519_dalek::VerifyingKey;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ManifestError {
    BadSignature,
    NotSigned,
    BadManifest(String),
    TooNew,
}

/// The first line that isn't blank or a comment.
pub fn key_line(text: &str) -> Option<&str> {
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with('#'))
}

/// Parse a base64 Ed25519 public key from a commentable key file.
pub fn parse_public_key(text: &str) -> Option<VerifyingKey> {
    let bytes: [u8; 32] = BASE64.decode(key_line(text)?).ok()?.try_into().ok()?;
    VerifyingKey::from_bytes(&bytes).ok()
}

/// Verify the original bytes, then check the format before decoding the
/// product's manifest. A newer signed format takes precedence over errors
/// in fields an older build does not understand.
pub fn verify_manifest<T: DeserializeOwned>(
    json: &[u8],
    signature: &str,
    key: &VerifyingKey,
    supported_format: u32,
) -> Result<T, ManifestError> {
    let signature: [u8; 64] = BASE64
        .decode(signature.trim())
        .ok()
        .and_then(|bytes| bytes.try_into().ok())
        .ok_or(ManifestError::BadSignature)?;
    key.verify(json, &Signature::from_bytes(&signature))
        .map_err(|_| ManifestError::NotSigned)?;
    #[derive(Deserialize)]
    struct Head {
        format: u32,
    }
    let head: Head = serde_json::from_slice(json)
        .map_err(|error| ManifestError::BadManifest(error.to_string()))?;
    if head.format > supported_format {
        return Err(ManifestError::TooNew);
    }
    serde_json::from_slice(json).map_err(|error| ManifestError::BadManifest(error.to_string()))
}

/// A file name without a directory, suitable for an asset next to the manifest.
pub fn is_plain_file_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 128
        && name != "."
        && name != ".."
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    struct Fixture {
        version: String,
    }

    #[test]
    fn accepts_existing_signed_payloads_and_checks_format_before_fields() {
        let signer = SigningKey::from_bytes(&[4; 32]);
        let key_file = format!(
            "# Update key\n\n{}\n",
            BASE64.encode(signer.verifying_key().as_bytes())
        );
        let key = parse_public_key(&key_file).unwrap();
        assert_eq!(parse_public_key("# Empty\n"), None);

        let manifest = br#"{"format":1,"version":"2026.11.23"}"#;
        let signature = BASE64.encode(signer.sign(manifest).to_bytes());
        assert_eq!(
            verify_manifest::<Fixture>(manifest, &signature, &key, 1).unwrap(),
            Fixture {
                version: "2026.11.23".to_owned()
            },
        );
        assert_eq!(
            verify_manifest::<Fixture>(b"unverified bytes", &signature, &key, 1),
            Err(ManifestError::NotSigned),
        );
        assert_eq!(
            verify_manifest::<Fixture>(manifest, "", &key, 1),
            Err(ManifestError::BadSignature),
        );

        let newer = br#"{"format":2}"#;
        let signature = BASE64.encode(signer.sign(newer).to_bytes());
        assert_eq!(
            verify_manifest::<Fixture>(newer, &signature, &key, 1),
            Err(ManifestError::TooNew),
        );
        assert!(matches!(
            verify_manifest::<Fixture>(newer, &signature, &key, 2),
            Err(ManifestError::BadManifest(_)),
        ));
    }

    #[test]
    fn asset_names_are_single_ascii_components() {
        for name in ["build+123.apk", "Study-App_0.1.tar.gz", "notes.json"] {
            assert!(is_plain_file_name(name));
        }
        for name in ["", ".", "..", "a/b", "a\\b", "a%2fb", "حديث.zip"] {
            assert!(!is_plain_file_name(name));
        }
        assert!(!is_plain_file_name(&"a".repeat(129)));
    }
}
