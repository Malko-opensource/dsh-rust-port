use crate::errno_predicates::port_store_98ead2638c19::io_at_16715 as report_cleanup_failure;
use super::{cancelled, contract, Result, StoreFailure};
use crate::atomic_write::AbortSignal;
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    io,
    path::{Component, Path, PathBuf},
    sync::{LazyLock, Mutex},
};
use tokio::{
    fs::{self, File},
    io::{AsyncReadExt, AsyncWriteExt},
};

/// Pull the next owned or borrowed chunk only after the previous write completes.
#[allow(async_fn_in_trait)]
pub trait Chunks {
    type Item: AsRef<[u8]>;
    async fn next(&mut self) -> Result<Option<Self::Item>>;
}
struct Single<'a>(Option<&'a [u8]>);
impl<'a> Chunks for Single<'a> {
    type Item = &'a [u8];
    async fn next(&mut self) -> Result<Option<Self::Item>> {
        Ok(self.0.take())
    }
}
#[derive(Debug)]
pub struct Published {
    pub sha256: String,
    pub bytes: f64,
}
struct Staged {
    temp: Temporary,
    boundary: PathBuf,
    facts: Published,
}
struct Temporary(Option<PathBuf>);
impl Temporary {
    fn path(&self) -> &Path {
        self.0.as_deref().expect("owned stage")
    }
    async fn remove(&mut self) -> io::Result<()> {
        if let Some(p) = &self.0 {
            match fs::remove_file(p).await {
                Err(e) if report_cleanup_failure(&e) => return Err(e),
                Ok(()) | Err(_) => {}
            }
            self.0 = None;
        }
        Ok(())
    }
}
impl Drop for Temporary {
    fn drop(&mut self) {
        if let Some(p) = self.0.take() {
            let _ = std::fs::remove_file(p);
        }
    }
}
fn resolved(path: &Path) -> io::Result<PathBuf> {
    let mut out = PathBuf::new();
    for part in std::path::absolute(path)?.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    Ok(out)
}
async fn chmod(path: &Path, bits: u32) -> io::Result<()> {
    #[cfg(unix)]
    let permissions = {
        use std::os::unix::fs::PermissionsExt;
        std::fs::Permissions::from_mode(bits)
    };
    #[cfg(windows)]
    let permissions = {
        let mut p = fs::metadata(path).await?.permissions();
        p.set_readonly(bits & 0o200 == 0);
        p
    };
    fs::set_permissions(path, permissions).await
}
async fn sync_directory(path: &Path) -> io::Result<()> {
    #[cfg(not(windows))]
    {
        File::open(path).await?.sync_all().await
    }
    #[cfg(windows)]
    {
        let _ = path;
        Ok(())
    }
}
async fn ensure_directory(path: &Path, boundary: &Path) -> io::Result<()> {
    let mut create = fs::DirBuilder::new();
    create.recursive(true);
    #[cfg(unix)]
    create.mode(0o700);
    create.create(path).await?;
    chmod(path, 0o700).await?;
    for level in path.ancestors().take_while(|p| *p != boundary) {
        if let Some(parent) = level.parent() {
            sync_directory(parent).await?;
        }
    }
    Ok(())
}
async fn durable_home(root: &Path) -> io::Result<PathBuf> {
    static DURABLE: LazyLock<Mutex<HashSet<PathBuf>>> =
        LazyLock::new(|| Mutex::new(HashSet::new()));
    let root = resolved(root)?;
    let home = root
        .ancestors()
        .nth(2)
        .unwrap_or_else(|| root.ancestors().last().unwrap());
    let already_synced = DURABLE.lock().unwrap().contains(home);
    if !already_synced {
        ensure_directory(home, home.ancestors().last().unwrap()).await?;
        DURABLE.lock().unwrap().insert(home.to_owned());
    }
    Ok(home.to_owned())
}
async fn stage<C: Chunks>(
    root: &Path,
    chunks: &mut C,
    signal: Option<&AbortSignal>,
) -> Result<Staged> {
    let boundary = durable_home(root).await?;
    let staging = resolved(&root.join(contract::STAGING))?;
    ensure_directory(&staging, &boundary).await?;
    let path = staging.join(uuid::Uuid::new_v4().to_string());
    let mut options = fs::OpenOptions::new();
    options.create_new(true).write(true);
    #[cfg(unix)]
    options.mode(0o600);
    let mut handle = options.open(&path).await.map_err(|e| {
        let failure = StoreFailure::from(e);
        if signal.and_then(AbortSignal::reason).is_some() {
            failure
        } else {
            failure.write_failed()
        }
    })?;
    let mut temp = Temporary(Some(path));
    let result: Result<Published> = async {
        let mut hash = Sha256::new();
        let mut bytes = 0.0;
        while let Some(chunk) = chunks.next().await? {
            cancelled(signal)?;
            let chunk = chunk.as_ref();
            handle.write_all(chunk).await?;
            hash.update(chunk);
            bytes += chunk.len() as f64;
        }
        cancelled(signal)?;
        handle.flush().await?;
        handle.sync_all().await?;
        cancelled(signal)?;
        Ok(Published {
            sha256: crate::digest::hex(&hash.finalize()),
            bytes,
        })
    }
    .await;
    drop(handle);
    match result {
        Ok(facts) => Ok(Staged {
            temp,
            boundary,
            facts,
        }),
        Err(e) => {
            temp.remove().await?;
            if signal.and_then(AbortSignal::reason).is_some() {
                Err(e)
            } else {
                Err(e.write_failed())
            }
        }
    }
}
async fn file_digest(path: &Path) -> io::Result<String> {
    let mut file = File::open(path).await?;
    let mut hash = Sha256::new();
    let mut buf = vec![0; 64 * 1024];
    loop {
        let n = file.read(&mut buf).await?;
        if n == 0 {
            break;
        }
        hash.update(&buf[..n]);
    }
    Ok(crate::digest::hex(&hash.finalize()))
}
async fn link_or_verify(source: &Path, target: &Path, expected: &str) -> Result<()> {
    match fs::hard_link(source, target).await {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            if file_digest(target).await? != expected {
                return Err(contract::corrupt_object().into());
            }
            Ok(())
        }
        Err(e) => Err(e.into()),
    }
}
async fn seal(root: &Path, target: &Path, parent: &Path) -> io::Result<()> {
    chmod(target, 0o400).await?;
    let stop = resolved(root)?;
    for p in parent.ancestors().take_while(|p| *p != stop.as_path()) {
        sync_directory(p).await?;
    }
    Ok(())
}
async fn publish_stage(root: &Path, target: &Path, mut staged: Staged) -> Result<Published> {
    let result: Result<()> = async {
        let target = resolved(target)?;
        let parent = target.parent().unwrap_or(&target);
        ensure_directory(parent, &staged.boundary).await?;
        link_or_verify(staged.temp.path(), &target, &staged.facts.sha256).await?;
        // NTFS shares the read-only attribute across every link to an inode.
        // Remove the temporary name before marking the final name read-only.
        staged.temp.remove().await?;
        seal(root, &target, parent).await?;
        Ok(())
    }
    .await;
    if let Err(e) = result {
        staged.temp.remove().await?;
        return Err(e.write_failed());
    }
    Ok(staged.facts)
}
pub async fn publish_immutable_object(
    root: &Path,
    target: &Path,
    data: &[u8],
    sha256: &str,
) -> Result<()> {
    let mut staged = stage(root, &mut Single(Some(data)), None).await?;
    if staged.facts.sha256 != sha256 {
        staged.temp.remove().await?;
        return Err(contract::digest_mismatch().into());
    }
    publish_stage(root, target, staged).await?;
    Ok(())
}
pub async fn publish_immutable_object_stream<C: Chunks>(
    root: &Path,
    chunks: &mut C,
    target_for: impl FnOnce(&str, f64) -> Result<PathBuf>,
    signal: Option<&AbortSignal>,
) -> Result<Published> {
    let mut staged = stage(root, chunks, signal).await?;
    let target = match target_for(&staged.facts.sha256, staged.facts.bytes) {
        Ok(p) => p,
        Err(e) => {
            staged.temp.remove().await?;
            return Err(e);
        }
    };
    publish_stage(root, &target, staged).await
}
pub async fn publish_immutable_alias(
    root: &Path,
    source: &Path,
    target: &Path,
    sha256: &str,
) -> Result<()> {
    let result: Result<()> = async {
        let boundary = durable_home(root).await?;
        let target = resolved(target)?;
        let parent = target.parent().unwrap_or(&target);
        ensure_directory(parent, &boundary).await?;
        link_or_verify(source, &target, sha256).await?;
        seal(root, &target, parent).await?;
        Ok(())
    }
    .await;
    result.map_err(StoreFailure::write_failed)
}
