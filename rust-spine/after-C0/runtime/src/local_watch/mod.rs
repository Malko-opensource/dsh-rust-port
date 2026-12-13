//! The local filesystem watch capability. The caller resolves the process path
//! and supplies the result of fs-local's cancellable metadata lookup.
use std::path::Path;

#[cfg(any(windows, test))]
mod contract;
#[cfg(windows)]
mod native;
#[cfg(windows)]
mod win_io;

pub struct LocalWatch {
    #[cfg(windows)]
    worker: Option<native::Worker>,
}

impl LocalWatch {
    /// Returns after the selected watcher has been initialized and its
    /// initial listing consumed. `changed` must enqueue work and return promptly.
    pub fn open(
        path: &Path,
        directory: bool,
        changed: impl Fn(Result<(), String>) + Send + Sync + 'static,
        cancelled: impl Fn() -> bool,
    ) -> Result<Self, String> {
        if cancelled() {
            return Err("The operation was aborted".into());
        }
        #[cfg(windows)]
        {
            let path = std::path::absolute(path).map_err(|e| e.to_string())?;
            let changed = std::sync::Arc::new(changed);
            let result = native::Worker::start(&path, directory, changed.clone(), &cancelled);
            if cancelled() {
                if let Ok(Some(worker)) = result {
                    worker.close()?;
                }
                return Err("The operation was aborted".into());
            }
            match result {
                Ok(worker) => Ok(Self { worker }),
                Err(error) => {
                    changed(Err(error.clone()));
                    Err(error)
                }
            }
        }
        #[cfg(not(windows))]
        {
            let _ = (path, directory);
            let error = "Native local filesystem watching requires Windows".to_string();
            changed(Err(error.clone()));
            Err(error)
        }
    }

    /// Waits for callbacks and pending directory reads to finish.
    #[allow(unused_mut)]
    pub fn close(mut self) -> Result<(), String> {
        #[cfg(windows)]
        if let Some(worker) = self.worker.take() {
            return worker.close();
        }
        Ok(())
    }
}

impl Drop for LocalWatch {
    fn drop(&mut self) {
        #[cfg(windows)]
        if let Some(worker) = self.worker.take() {
            let _ = worker.close();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::contract::*;
    use std::path::Path;

    #[test]
    fn parent_is_traversable_but_only_the_exact_file_invalidates() {
        let parent = Path::new("work");
        let target = parent.join("selected");
        let other = parent.join("Selected");
        assert_eq!(root(&target, false), parent);
        assert!(!ignored(false, parent, &target, parent));
        assert!(!notify(false, &target, parent));
        assert!(ignored(false, parent, &target, &other));
        assert!(!notify(false, &target, &other));
        assert!(!ignored(false, parent, &target, &target));
        assert!(notify(false, &target, &target));
    }

    #[test]
    fn directory_and_direct_children_invalidate_without_the_file_filter() {
        let target = Path::new("work");
        assert_eq!(root(target, true), target);
        for entry in [target.to_owned(), target.join("child")] {
            assert!(!ignored(true, target, target, &entry));
            assert!(notify(true, target, &entry));
        }
    }
}
