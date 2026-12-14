use crate::errno_predicates::port_file_store_0e045de161b7::io_at_6450 as file_is_missing;
use super::{
    cancelled, contract, digest, publish_immutable_alias, publish_immutable_object,
    publish_immutable_object_stream, Chunks, FileRef, LocalAttachments, Result, StoreFailure,
};
use crate::{
    atomic_write::AbortSignal,
    error_classes::NativeCause,
    wire::{WireNumber, WireText},
};
use sha2::{Digest, Sha256};
use std::{io, path::PathBuf};
use tokio::{fs::File, io::AsyncReadExt};

fn windows_device(clean: &str) -> bool {
    let stem = clean
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end_matches(['.', ' '])
        .to_ascii_lowercase();
    matches!(stem.as_str(), "con" | "prn" | "aux" | "nul")
        || (stem.len() == 4
            && (stem.starts_with("com") || stem.starts_with("lpt"))
            && matches!(stem.as_bytes()[3], b'1'..=b'9'))
}
pub fn file_leaf_name(input: Option<&WireText>) -> String {
    let Some(text) = input else {
        return "file".into();
    };
    let leaf = text
        .0
        .rsplit(|&v| matches!(v, 47 | 92))
        .next()
        .unwrap_or(&[]);
    let clean: Vec<u16> = leaf
        .iter()
        .copied()
        .filter(|&v| v > 31 && v != 127)
        .map(|v| {
            if matches!(v, 60 | 62 | 58 | 34 | 124 | 63 | 42) {
                95
            } else {
                v
            }
        })
        .collect();
    // Buffer.from(value).toString('utf8') replaces isolated surrogates.
    let decoded = String::from_utf16_lossy(crate::js_text::trim(&clean));
    let clean = decoded.trim_end_matches(['.', ' ']);
    let mut prefixed = if windows_device(clean) {
        format!("_{clean}")
    } else {
        clean.to_owned()
    };
    let mut end = prefixed.len().min(contract::NAME_BYTES);
    while !prefixed.is_char_boundary(end) {
        end -= 1;
    }
    prefixed.truncate(end);
    let leaf = prefixed.trim_end_matches(['.', ' ']);
    if leaf.is_empty() {
        return "file".into();
    }
    leaf.into()
}
fn make_ref(hash: &str, name: String, bytes: f64) -> FileRef {
    FileRef {
        f_attachmentId: WireText::from(format!("sha256:{hash}").as_str()).into(),
        f_name: WireText::from(name.as_str()),
        f_bytes: WireNumber::from_finite(bytes).expect("finite file size"),
    }
}
fn validated_file(reference: &FileRef) -> Result<(String, String)> {
    let id = &reference.f_attachmentId.value().0;
    let hash = String::from_utf16(id).ok().and_then(|s| {
        s.strip_prefix("sha256:")
            .filter(|v| {
                v.len() == 64
                    && v.bytes()
                        .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
            })
            .map(str::to_owned)
    });
    let name = file_leaf_name(Some(&reference.f_name));
    let Some(hash) = hash.filter(|_| reference.f_name.0.iter().copied().eq(name.encode_utf16()))
    else {
        return Err(contract::invalid_file_ref().into());
    };
    Ok((hash, name))
}
impl LocalAttachments {
    fn file_object(&self, hash: &str) -> PathBuf {
        self.root
            .join(contract::FILE_OBJECTS)
            .join(&hash[..contract::FILE_OBJECTS_SHARD])
            .join(hash)
    }
    fn file_name(&self, hash: &str, name: &str) -> PathBuf {
        self.root
            .join(contract::FILE_NAMES)
            .join(&hash[..contract::FILE_NAMES_SHARD])
            .join(hash)
            .join(name)
    }
    pub fn stored_file_path(&self, reference: &FileRef) -> Result<PathBuf> {
        let (hash, name) = validated_file(reference)?;
        Ok(self.file_name(&hash, &name))
    }
    pub async fn save_file(&self, data: &[u8], name: Option<&WireText>) -> Result<FileRef> {
        let hash = digest(data);
        let reference = make_ref(&hash, file_leaf_name(name), data.len() as f64);
        let object = self.file_object(&hash);
        publish_immutable_object(&self.root, &object, data, &hash).await?;
        publish_immutable_alias(
            &self.root,
            &object,
            &self.stored_file_path(&reference)?,
            &hash,
        )
        .await?;
        Ok(reference)
    }
    pub async fn save_file_stream<C: Chunks>(
        &self,
        data: &mut C,
        name: Option<&WireText>,
        signal: Option<&AbortSignal>,
    ) -> Result<FileRef> {
        let name = file_leaf_name(name);
        let object = publish_immutable_object_stream(
            &self.root,
            data,
            |hash, _| Ok(self.file_object(hash)),
            signal,
        )
        .await?;
        let reference = make_ref(&object.sha256, name, object.bytes);
        cancelled(signal)?;
        publish_immutable_alias(
            &self.root,
            &self.file_object(&object.sha256),
            &self.stored_file_path(&reference)?,
            &object.sha256,
        )
        .await?;
        cancelled(signal)?;
        Ok(reference)
    }
    pub fn read_file_stream<'a>(
        &'a self,
        reference: &'a FileRef,
        signal: Option<&'a AbortSignal>,
    ) -> FileReadStream<'a> {
        FileReadStream {
            store: self,
            reference,
            signal,
            file: None,
            expected: String::new(),
            hash: Sha256::new(),
            bytes: 0.0,
            done: false,
        }
    }
}
pub struct FileReadStream<'a> {
    store: &'a LocalAttachments,
    reference: &'a FileRef,
    signal: Option<&'a AbortSignal>,
    file: Option<File>,
    expected: String,
    hash: Sha256,
    bytes: f64,
    done: bool,
}
impl FileReadStream<'_> {
    fn fail_io(&self, e: io::Error) -> StoreFailure {
        if let Err(cancel) = cancelled(self.signal) {
            return cancel;
        }
        if file_is_missing(&e) {
            contract::missing_file().into()
        } else {
            contract::read_failed(NativeCause::from_error(e)).into()
        }
    }
    async fn step(&mut self) -> Result<Option<Vec<u8>>> {
        cancelled(self.signal)?;
        if self.file.is_none() {
            let (hash, name) = validated_file(self.reference)?;
            self.file = Some(
                File::open(self.store.file_name(&hash, &name))
                    .await
                    .map_err(|e| self.fail_io(e))?,
            );
            self.expected = hash;
        }
        let mut data = vec![0; contract::CHUNK_BYTES];
        let n = self
            .file
            .as_mut()
            .unwrap()
            .read(&mut data)
            .await
            .map_err(|e| self.fail_io(e))?;
        cancelled(self.signal)?;
        if n == 0 {
            if self.bytes != self.reference.f_bytes.get()
                || crate::digest::hex(&std::mem::take(&mut self.hash).finalize()) != self.expected
            {
                return Err(contract::corrupt_file().into());
            }
            return Ok(None);
        }
        data.truncate(n);
        self.hash.update(&data);
        self.bytes += n as f64;
        Ok(Some(data))
    }
}
impl Chunks for FileReadStream<'_> {
    type Item = Vec<u8>;
    async fn next(&mut self) -> Result<Option<Vec<u8>>> {
        if self.done {
            return Ok(None);
        }
        let result = self.step().await;
        if !matches!(result, Ok(Some(_))) {
            self.done = true;
            self.file = None;
        }
        result
    }
}
