//! Windows type-check of the index file creation in session_query/mod.rs
//! `open_database` (copied verbatim; the SQLite part needs MSVC to build).
pub fn create_index_file(path: &str) -> Result<String, String> {
    let actual = if path == ":memory:" {
        path.to_string()
    } else {
        let absolute = std::path::absolute(path).map_err(|e| e.to_string())?;
        if let Some(parent) = absolute.parent() {
            let mut builder = std::fs::DirBuilder::new();
            builder.recursive(true);
            // The original's `mode: 0o700` only has meaning on Unix; Windows keeps the default ACL.
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                builder.mode(0o700);
            }
            builder.create(parent).map_err(|e| e.to_string())?;
        }
        {
            let mut options = std::fs::OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            match options.open(&absolute) {
                Ok(_) => {}
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(e.to_string()),
            }
        }
        absolute.to_string_lossy().into_owned()
    };
    Ok(actual)
}
