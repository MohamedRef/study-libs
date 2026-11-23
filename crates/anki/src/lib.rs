//! Anki identities and collection encoding shared by medical study apps.

use sha1::Sha1;
use sha2::{Digest, Sha256};

#[cfg(not(target_arch = "wasm32"))]
mod collection;
#[cfg(not(target_arch = "wasm32"))]
pub use collection::{CollectionNote, encode_collection};

/// make_apkg.py's `mid()`: the first 8 hex digits of the name's SHA-1.
pub fn stable_id(name: &str) -> i64 {
    let digest = Sha1::digest(name.as_bytes());
    i64::from(u32::from_be_bytes([
        digest[0], digest[1], digest[2], digest[3],
    ]))
}

/// genanki's GUID algorithm uses the first eight SHA-256 bytes in base91.
pub fn guid_for(value: &str) -> String {
    const TABLE: &[u8] =
        b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!#$%&()*+,-./:;<=>?@[]^_`{|}~";
    let digest = Sha256::digest(value.as_bytes());
    let mut n = u64::from_be_bytes(digest[..8].try_into().unwrap());
    let mut out = Vec::new();
    while n > 0 {
        out.push(TABLE[(n % TABLE.len() as u64) as usize]);
        n /= TABLE.len() as u64;
    }
    out.reverse();
    String::from_utf8(out).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn note_and_model_identities_match_existing_decks() {
        assert_eq!(guid_for("hb.L01.001"), "kO@wJGlHO&");
        assert_eq!(guid_for("cvs.L04.001"), "Lz#&&A3Z1k");
        assert_eq!(stable_id("batna-basic-v1"), 89_591_256);
        assert_eq!(stable_id("steps-basic-v1"), 1_650_575_226);
    }
}
