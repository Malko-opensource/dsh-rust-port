use ported_runtime::{
    atomic_write::AbortSignal,
    attachment_store::*,
    error_classes::NativeCause,
    read_image::AttachmentRef,
    wire::{MaybeMissing, WireText},
};
use serde::{Deserialize, Serialize};
use serde_json::value::{to_raw_value, RawValue};
use sha2::{Digest, Sha256};
use std::{cell::RefCell, collections::BTreeMap, io, path::PathBuf, sync::Arc};
fn raw(v: impl Serialize) -> Box<RawValue> {
    to_raw_value(&v).unwrap()
}
fn hash(data: &[u8]) -> String {
    Sha256::digest(data)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
#[derive(Deserialize)]
struct Case {
    op: String,
    root: PathBuf,
    name: Option<WireText>,
    #[serde(default)]
    data: Vec<u8>,
    #[serde(default)]
    chunks: Vec<Vec<u8>>,
    #[serde(default)]
    names: Vec<WireText>,
    file: Option<FileRef>,
    image: Option<AttachmentRef>,
    upload: Option<EncodedFile>,
    images: Option<Vec<EncodedImage>>,
    abort: Option<usize>,
    fail: Option<usize>,
    sha: Option<String>,
}
struct Source<'a> {
    chunks: std::vec::IntoIter<Vec<u8>>,
    signal: &'a AbortSignal,
    abort: Option<usize>,
    fail: Option<usize>,
    i: usize,
    marker: Arc<String>,
}
impl Chunks for Source<'_> {
    type Item = Vec<u8>;
    async fn next(&mut self) -> Result<Option<Vec<u8>>> {
        if self.abort == Some(self.i) {
            self.signal
                .abort_with(self.marker.clone(), "cancelled".into())
        }
        if self.fail == Some(self.i) {
            return Err(StoreFailure::Rejected(NativeCause::new(
                "source stopped".to_owned(),
            )));
        }
        self.i += 1;
        Ok(self.chunks.next())
    }
}
struct Admission<'a> {
    store: &'a LocalAttachments,
    calls: &'a RefCell<Vec<Box<RawValue>>>,
}
fn input(data: &[u8], media: Option<&str>, name: Option<&WireText>) -> Box<RawValue> {
    let mut v = BTreeMap::from([("data", raw(data))]);
    if let Some(m) = media {
        v.insert("mediaType", raw(m));
    }
    if let Some(n) = name {
        v.insert("name", raw(n));
    }
    raw(v)
}
impl FileAdmission for Admission<'_> {
    async fn save_file_bytes(&self, data: Vec<u8>, name: Option<&WireText>) -> Result<FileRef> {
        self.calls.borrow_mut().push(input(&data, None, name));
        self.store.save_file(&data, name).await
    }
}
impl ImageBatchAdmission for Admission<'_> {
    async fn save_images(&self, values: Vec<ImageInput>) -> Result<Vec<AttachmentRef>> {
        let batch: Vec<_> = values
            .iter()
            .map(|v| {
                input(
                    &v.data,
                    Some(v.media_type.wire_value()),
                    match &v.name {
                        MaybeMissing::Present(n) => Some(n),
                        MaybeMissing::Missing => None,
                    },
                )
            })
            .collect();
        self.calls.borrow_mut().push(raw(batch));
        Ok(values.iter().map(|v|{
            let json=serde_json::json!({"attachmentId":hash(&v.data),"mediaType":v.media_type.wire_value(),"bytes":v.data.len(),"width":1,"height":1});
            serde_json::from_str(&json.to_string()).unwrap()
        }).collect())
    }
}
async fn run(c: Case) -> Box<RawValue> {
    let store = LocalAttachments::new(c.root);
    let mut events = Vec::new();
    let signal = AbortSignal::default();
    let marker = Arc::new("cancelled".to_string());
    let calls = RefCell::default();
    let spy = Admission {
        store: &store,
        calls: &calls,
    };
    let value: Result<Box<RawValue>> = async {
        Ok(match c.op.as_str() {
            "leaf" => raw(file_leaf_name(c.name.as_ref())),
            "save" => raw(store.save_file(&c.data, c.name.as_ref()).await?),
            "stream" | "target-error" => {
                let mut source = Source {
                    chunks: c.chunks.into_iter(),
                    signal: &signal,
                    abort: c.abort,
                    fail: c.fail,
                    i: 0,
                    marker: marker.clone(),
                };
                if c.op == "stream" {
                    raw(store
                        .save_file_stream(&mut source, c.name.as_ref(), Some(&signal))
                        .await?)
                } else {
                    publish_immutable_object_stream(
                        store.root(),
                        &mut source,
                        |_, _| {
                            Err(StoreFailure::Rejected(NativeCause::new(
                                "target stopped".to_owned(),
                            )))
                        },
                        Some(&signal),
                    )
                    .await?;
                    raw(true)
                }
            }
            "read" => {
                let mut stream = store.read_file_stream(c.file.as_ref().unwrap(), Some(&signal));
                loop {
                    if c.abort == Some(events.len()) {
                        signal.abort_with(marker.clone(), "cancelled".into())
                    }
                    match stream.next().await {
                        Ok(Some(bytes)) => events.push((bytes.len(), hash(&bytes))),
                        Ok(None) => break,
                        Err(e) => {
                            assert!(stream.next().await?.is_none());
                            return Err(e);
                        }
                    }
                }
                raw(true)
            }
            "parallel" => {
                let mut tasks = Vec::new();
                for name in c.names {
                    let store = store.clone();
                    let bytes = c.data.clone();
                    tasks.push(tokio::spawn(async move {
                        store.save_file(&bytes, Some(&name)).await
                    }));
                }
                let mut refs = Vec::new();
                for task in tasks {
                    refs.push(task.await.unwrap()?);
                }
                raw(refs)
            }
            "file-admission" => raw(admit_encoded_file(&spy, c.upload.unwrap()).await?),
            "image-admission" => raw(admit_encoded_images(&spy, c.images.unwrap()).await?),
            "commit" => raw(store
                .commit_prepared_image(&c.data, c.image.unwrap())
                .await?),
            "publish" => {
                publish_immutable_object(
                    store.root(),
                    &store.root().join("direct/object"),
                    &c.data,
                    &c.sha.unwrap(),
                )
                .await?;
                raw(true)
            }
            "alias-error" => {
                publish_immutable_alias(
                    store.root(),
                    &store.root().join("no-source"),
                    &store.root().join("direct/alias"),
                    &c.sha.unwrap(),
                )
                .await?;
                raw(true)
            }
            op => panic!("unknown case {op}"),
        })
    }
    .await;
    let mut fields = BTreeMap::from([("chunks", raw(events)), ("calls", raw(calls.into_inner()))]);
    match value {
        Ok(v) => {
            fields.insert("value", v);
        }
        Err(StoreFailure::Attachment(e)) => {
            let mut failure = BTreeMap::from([
                ("name", raw(e.name())),
                ("code", raw(e.field("code"))),
                ("message", raw(e.message)),
            ]);
            if let Some(c) = e.cause {
                failure.insert(
                    "cause",
                    raw(c
                        .downcast_ref::<String>()
                        .map(String::as_str)
                        .unwrap_or("io")),
                );
            }
            fields.insert("error", raw(failure));
        }
        Err(StoreFailure::Aborted(reason)) => {
            let other: Arc<dyn std::any::Any + Send + Sync> = marker;
            assert!(Arc::ptr_eq(&reason.value, &other));
            fields.insert("error", raw("cancelled"));
        }
        Err(StoreFailure::Rejected(cause)) => {
            fields.insert("error", raw(cause.downcast_ref::<String>().unwrap()));
        }
        Err(StoreFailure::Io(e)) => {
            panic!("unexpected raw I/O error: {e}")
        }
    }
    raw(fields)
}
fn main() {
    let cases: Vec<Case> = serde_json::from_reader(io::stdin().lock()).unwrap();
    let rt = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let answers = rt.block_on(async {
        let mut answers = Vec::new();
        for c in cases {
            answers.push(run(c).await);
        }
        answers
    });
    serde_json::to_writer(io::stdout().lock(), &answers).unwrap();
}
