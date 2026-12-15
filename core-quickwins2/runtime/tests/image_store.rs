use image::{DynamicImage, ImageFormat};
use ported_runtime::image_store::{read_image, ImageReference};
use sha2::{Digest, Sha256};
use std::{
    fmt::Write,
    fs,
    io::Cursor,
    path::{Path, PathBuf},
};

fn install(root: &Path, data: &[u8], media: &str) -> (PathBuf, ImageReference) {
    let hash = Sha256::digest(data)
        .iter()
        .fold(String::new(), |mut s, byte| {
            write!(s, "{byte:02x}").unwrap();
            s
        });
    let path = root.join("objects").join(&hash[..2]).join(&hash);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, data).unwrap();
    (
        path,
        ImageReference {
            attachment_id: format!("sha256:{hash}"),
            bytes: data.len() as u64,
            media_type: media.into(),
            width: 3,
            height: 2,
        },
    )
}

#[test]
fn reads_original_bytes_for_each_stored_raster_format() {
    let root = tempfile::tempdir().unwrap();
    for (format, media) in [
        (ImageFormat::Png, "image/png"),
        (ImageFormat::Jpeg, "image/jpeg"),
        (ImageFormat::Gif, "image/gif"),
        (ImageFormat::WebP, "image/webp"),
    ] {
        let mut encoded = Cursor::new(Vec::new());
        DynamicImage::new_rgb8(3, 2)
            .write_to(&mut encoded, format)
            .unwrap();
        let bytes = encoded.into_inner();
        let (_, mut reference) = install(root.path(), &bytes, media);
        assert_eq!(read_image(root.path(), &reference).unwrap(), bytes);
        reference.height = 3;
        assert_eq!(
            read_image(root.path(), &reference).unwrap_err().code.as_str(),
            "ATTACHMENT_CORRUPT"
        );
    }
}

#[test]
fn distinguishes_hash_mismatch_absent_object_malformed_header_and_invalid_identifier() {
    let root = tempfile::tempdir().unwrap();
    let (path, mut reference) = install(root.path(), b"not an image", "image/png");
    assert_eq!(
        read_image(root.path(), &reference).unwrap_err().code.as_str(),
        "INVALID_IMAGE"
    );
    fs::write(&path, b"different").unwrap();
    assert_eq!(
        read_image(root.path(), &reference).unwrap_err().code.as_str(),
        "ATTACHMENT_CORRUPT"
    );
    fs::remove_file(&path).unwrap();
    assert_eq!(
        read_image(root.path(), &reference).unwrap_err().code.as_str(),
        "ATTACHMENT_NOT_FOUND"
    );
    reference.attachment_id = "../note".into();
    assert_eq!(
        read_image(root.path(), &reference).unwrap_err().code.as_str(),
        "INVALID_ATTACHMENT_REF"
    );
}
