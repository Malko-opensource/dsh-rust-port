//! dsh-attachment and dsh-attachment-local seams. Expected values were
//! recorded by running the original `LocalAttachmentStore.Config` under Node
//! (core-fs/node/att-config*.mjs).
use super::local::{LocalAttachmentStore, LocalConfig};
use super::*;
use serde_json::json;

fn code(failure: &StoreFailure) -> (String, String) {
    match failure {
        StoreFailure::Attachment(error) => (
            error.message_string(),
            error.field("code").map(|c| String::from_utf16_lossy(&c.0)).unwrap_or_default(),
        ),
        other => panic!("not an AttachmentError: {other:?}"),
    }
}

#[test]
fn local_config_follows_schemastery() {
    for input in [json!({}), json!(null)] {
        let config = LocalConfig::parse(&input).unwrap();
        assert_eq!(config.dsh_home, None);
        let limits = &config.settings.limits;
        assert_eq!(
            (limits.f_maxImageBytes.get(), limits.f_maxImagesPerMessage.get(), limits.f_maxMessageImageBytes.get()),
            (52428800.0, 20.0, 209715200.0)
        );
        assert_eq!((limits.f_maxImagePixels.get(), limits.f_maxImageDimension.get()), (64000000.0, 65535.0));
        let policy = &config.settings.policy;
        assert_eq!((policy.max_pixels, policy.max_dimension, policy.max_bytes), (4194304.0, 8192.0, 4194304.0));
        assert_eq!((config.request.min_shrink_factor, config.request.byte_headroom), (1.1, 0.95));
        assert_eq!(config.concurrency, 2);
    }
    assert_eq!(LocalConfig::parse(&json!({"dshHome": "/h"})).unwrap().dsh_home.as_deref(), Some("/h"));
    for (input, message) in [
        (json!({"dshHome": "/h", "maxImageBytes": 0}), "$.maxImageBytes expected number >= 1 but got 0"),
        (json!({"dshHome": "/h", "imageCompressionConcurrency": 9}), "$.imageCompressionConcurrency expected number <= 8 but got 9"),
        (json!({"dshHome": "/h", "requestImageByteHeadroom": 0}), "$.requestImageByteHeadroom expected number >= 5e-324 but got 0"),
        (json!({"dshHome": "/h", "requestImageMinShrinkFactor": 1}), "$.requestImageMinShrinkFactor expected number >= 1.0000000000000002 but got 1"),
        (json!([]), "expected object but got "),
        (json!({"dshHome": 1}), "$.dshHome expected string but got 1"),
        (json!({"maxImageBytes": 1.5}), "$.maxImageBytes expected number multiple of 1 but got 1.5"),
        (json!({"maxImageBytes": "5"}), "$.maxImageBytes expected number but got 5"),
        (json!({"imageCompressionConcurrency": 0}), "$.imageCompressionConcurrency expected number >= 1 but got 0"),
        (json!({"requestImageByteHeadroom": 1.5}), "$.requestImageByteHeadroom expected number <= 1 but got 1.5"),
        (json!({"maxImageBytes": 0, "imageCompressionConcurrency": 9}), "$.maxImageBytes expected number >= 1 but got 0"),
    ] {
        assert_eq!(LocalConfig::parse(&input).err().as_deref(), Some(message), "{input}");
    }
}

/// A provider that implements only the abstract members.
struct Minimal(ImageLimits);

impl AttachmentStore for Minimal {
    fn image_limits(&self) -> &ImageLimits {
        &self.0
    }
    fn validate_image(&self, _input: ImageInput) -> BoxFuture<'_, Result<()>> {
        Box::pin(async { Ok(()) })
    }
    fn save_image(&self, _input: ImageInput) -> BoxFuture<'_, Result<AttachmentRef>> {
        Box::pin(std::future::pending())
    }
    fn read_image(&self, _reference: AttachmentRef, _signal: Option<AbortSignal>) -> BoxFuture<'_, Result<StoredImage>> {
        Box::pin(std::future::pending())
    }
}

fn reference() -> AttachmentRef {
    serde_json::from_value(json!({
        "attachmentId": format!("sha256:{}", "0".repeat(64)),
        "mediaType": "image/png", "bytes": 1, "width": 1, "height": 1,
    }))
    .unwrap()
}

fn input(bytes: usize) -> ImageInput {
    ImageInput {
        data: vec![0; bytes],
        media_type: crate::read_image::MediaType::from_wire_value("image/png").unwrap(),
        name: MaybeMissing::Missing,
    }
}

/// The abstract class's defaults: no verbatim files, no request projection,
/// no host paths, and `validateImageBatch` before any member.
#[tokio::test]
async fn defaults_keep_the_abstract_rejections() {
    let mut limits = crate::raster::Settings::default().limits;
    limits.f_maxImagesPerMessage = crate::wire::WireNumber::from_finite(1.0).unwrap();
    let store = Minimal(limits);
    assert_eq!(
        code(&store.save_file(vec![1], None).await.err().unwrap()),
        ("The mounted attachment provider cannot store verbatim files.".into(), "ATTACHMENT_FILES_UNSUPPORTED".into())
    );
    let target: ImageRequestTarget =
        serde_json::from_value(json!({"width": 8, "height": 8, "maxImageBytes": 1000, "imageTargetBytes": 1000})).unwrap();
    let projected = store.read_image_request(reference(), target, None).await.err().unwrap();
    assert_eq!(
        code(&projected),
        ("The mounted attachment provider cannot derive model-request images.".into(), "ATTACHMENT_PROJECTION_UNSUPPORTED".into())
    );
    assert!(store.image_host_path(&reference()).unwrap().is_none());
    let file: FileRef = serde_json::from_value(json!({"attachmentId": format!("sha256:{}", "0".repeat(64)), "name": "a.txt", "bytes": 1})).unwrap();
    assert!(store.file_host_path(&file).unwrap().is_none());
    // `admitEncodedFile` decodes, then reaches the default `saveFile`.
    let encoded: EncodedFile = serde_json::from_value(json!({"data": "AQ=="})).unwrap();
    assert_eq!(code(&store.admit_encoded_file(encoded).await.err().unwrap()).1, "ATTACHMENT_FILES_UNSUPPORTED");
    let invalid: EncodedFile = serde_json::from_value(json!({"data": "A"})).unwrap();
    assert_eq!(code(&store.admit_encoded_file(invalid).await.err().unwrap()).1, "INVALID_FILE_BASE64");
    // Two images against a one-image limit: refused before validating any.
    let refused = store.save_images(vec![input(1), input(1)]).await.err().unwrap();
    assert_eq!(code(&refused).1, "TOO_MANY_IMAGES");
}

/// `<dshHome>/attachments/v1`, a verbatim file round trip, and host paths.
#[tokio::test]
async fn the_local_store_lives_under_the_home() {
    let dir = tempfile::Builder::new().prefix("attachments-").tempdir_in(std::env::var_os("DSH_FS_TEST_TMP").map(PathBuf::from).unwrap_or_else(std::env::temp_dir)).unwrap();
    let store = LocalAttachmentStore::new(dir.path(), LocalConfig::parse(&json!({})).unwrap()).unwrap();
    assert_eq!(store.root(), dir.path().join("attachments").join("v1"));
    let saved = store.save_file(b"hello".to_vec(), Some(WireText::from("a.txt"))).await.unwrap();
    let path = store.file_host_path(&saved).unwrap().unwrap();
    assert!(path.starts_with(store.root()), "{}", path.display());
    assert_eq!(std::fs::read(&path).unwrap(), b"hello");
    let encoded: EncodedFile = serde_json::from_value(json!({"data": "aGVsbG8=", "name": "a.txt"})).unwrap();
    let admitted = store.admit_encoded_file(encoded).await.unwrap();
    assert_eq!(serde_json::to_value(&admitted).unwrap(), serde_json::to_value(&saved).unwrap());
    let image = store.image_host_path(&reference()).unwrap().unwrap();
    assert!(image.starts_with(store.root()), "{}", image.display());
}
