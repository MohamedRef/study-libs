use std::io::{Cursor, Write as _};

use serde_json::{Map, Value};
use zip::CompressionMethod::{Deflated, Stored};
use zip::write::SimpleFileOptions;

/// Wrap an encoded collection and the caller's ordered media in an Anki
/// package. The caller supplies the note models, media names and order.
pub fn write_apkg<'a>(
    collection: &[u8],
    media: impl IntoIterator<Item = (&'a str, &'a [u8])>,
) -> Result<Vec<u8>, String> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let deflated = SimpleFileOptions::default().compression_method(Deflated);
    zip.start_file("collection.anki2", deflated)
        .map_err(|err| err.to_string())?;
    zip.write_all(collection).map_err(|err| err.to_string())?;
    let stored = SimpleFileOptions::default().compression_method(Stored);
    let mut index = Map::new();
    for (position, (name, bytes)) in media.into_iter().enumerate() {
        let key = position.to_string();
        zip.start_file(&key, stored)
            .map_err(|err| err.to_string())?;
        zip.write_all(bytes).map_err(|err| err.to_string())?;
        index.insert(key, Value::String(name.to_owned()));
    }
    zip.start_file("media", deflated)
        .map_err(|err| err.to_string())?;
    let index = serde_json::to_vec(&index).map_err(|err| err.to_string())?;
    zip.write_all(&index).map_err(|err| err.to_string())?;
    Ok(zip.finish().map_err(|err| err.to_string())?.into_inner())
}

#[cfg(test)]
mod tests {
    use std::io::Read as _;

    use super::*;

    #[test]
    fn existing_package_layout_survives_with_and_without_media() {
        fn entry(bytes: &[u8], name: &str) -> Vec<u8> {
            let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
            let mut content = Vec::new();
            zip.by_name(name)
                .unwrap()
                .read_to_end(&mut content)
                .unwrap();
            content
        }

        let plain = write_apkg(b"collection", []).unwrap();
        assert_eq!(entry(&plain, "collection.anki2"), b"collection");
        assert_eq!(entry(&plain, "media"), b"{}");

        let images = [
            ("second.png", &b"image 2"[..]),
            ("first.png", &b"image 1"[..]),
        ];
        let packaged = write_apkg(b"collection", images).unwrap();
        assert_eq!(entry(&packaged, "0"), b"image 2");
        assert_eq!(entry(&packaged, "1"), b"image 1");
        assert_eq!(
            entry(&packaged, "media"),
            br#"{"0":"second.png","1":"first.png"}"#
        );
    }
}
