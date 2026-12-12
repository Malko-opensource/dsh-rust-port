//! Windows type check of the PTY module (expC). Stubs only the two plugin_host aliases it names.
pub mod plugin_host {
    pub type BoxFuture<'a, T> = std::pin::Pin<Box<dyn std::future::Future<Output = T> + Send + 'a>>;
    pub mod registries {
        pub type Signal = tokio::sync::watch::Receiver<bool>;
    }
}
pub mod plugins {
    #[path = "/Volumes/Backup/dsh-rust-port-checks/expC-term/runtime/src/plugins/subprocess_terminal.rs"]
    pub mod subprocess_terminal;
}
