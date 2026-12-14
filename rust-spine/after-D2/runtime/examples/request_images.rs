use ported_runtime::{
    atomic_write::AbortSignal,
    attachment_store::{LocalAttachments, StoreFailure},
    raster::{
        request::{self, ResizePolicy, Target},
        Settings,
    },
    read_image::AttachmentRef,
};
use serde::Deserialize;
use serde_json::value::{to_raw_value, RawValue};
use std::{io, path::PathBuf};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Case {
    root: PathBuf,
    cache: PathBuf,
    reference: AttachmentRef,
    target: Target,
    policy: ResizePolicy,
    #[serde(default)]
    id_only: bool,
    #[serde(default)]
    abort: bool,
}
async fn evaluate(c: Case) -> Box<RawValue> {
    if c.id_only {
        return to_raw_value(&request::variant_id(&c.reference, &c.target, c.policy)).unwrap();
    }
    let store =
        LocalAttachments::with_request_settings(c.root, c.cache, Settings::default(), 1, c.policy)
            .unwrap();
    let signal = AbortSignal::default();
    if c.abort {
        signal.abort_error(io::Error::other("request cancelled"));
    }
    match store
        .read_image_request(c.reference, c.target, Some(&signal))
        .await
    {
        Ok(image) => to_raw_value(image.as_ref()).unwrap(),
        Err(e) => to_raw_value(&match e.as_ref() {
            StoreFailure::Attachment(e) => {
                serde_json::json!({"code":e.field("code"),"message":e.message_string()})
            }
            StoreFailure::Aborted(r) => serde_json::json!({"message":r.message}),
            unknown => panic!("unexpected request failure: {unknown:?}"),
        })
        .unwrap(),
    }
}
fn main() {
    let cases: Vec<Case> = serde_json::from_reader(io::stdin().lock()).unwrap();
    let rt = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let results = rt.block_on(async {
        let mut rows = Vec::new();
        for c in cases {
            rows.push(evaluate(c).await);
        }
        rows
    });
    serde_json::to_writer(io::stdout().lock(), &results).unwrap();
}
