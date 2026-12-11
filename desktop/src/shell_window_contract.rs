pub(crate) const SIZE:(f64,f64)=(1280.0,820.0);
pub(crate) const MIN_SIZE:(f64,f64)=(520.0,600.0);

#[cfg(windows)]
pub(crate) mod restart_focus {
    use std::ffi::OsStr;
    use std::sync::atomic::{AtomicBool, Ordering};

    pub(crate) struct Launch(AtomicBool);

    impl Launch {
        pub(crate) fn new(platform: &str, args: impl IntoIterator<Item = impl AsRef<OsStr>>) -> Self {
            let pending = platform == "win32"
                && args.into_iter().any(|arg| arg.as_ref() == OsStr::new("--updated"));
            Self(AtomicBool::new(pending))
        }

        pub(crate) fn choose_welcome(&self) {
            self.0.store(false, Ordering::Release);
        }

        pub(crate) fn after_show(&self, move_top: impl FnOnce(), focus: impl FnOnce()) {
            if self.0.swap(false, Ordering::AcqRel) {
                move_top();
                focus();
            }
        }
    }

    impl Default for Launch {
        fn default() -> Self {
            Self::new("win32", std::env::args_os())
        }
    }
}
