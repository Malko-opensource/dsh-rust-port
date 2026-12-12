//! Windows-target compile check of the shell plugin's process code. The
//! process modules are included unchanged; only the host API they touch is
//! stubbed here.
#![allow(dead_code)]

pub mod plugin_host {
    use serde_json::Value;
    use std::sync::Arc;

    pub type BoxFuture<'a, T> = std::pin::Pin<Box<dyn std::future::Future<Output = T> + Send + 'a>>;

    pub trait ServiceBridge: Send + Sync {
        fn project(&self) -> Option<Value> {
            None
        }
    }

    pub trait Plugin: Send + Sync {
        fn name(&self) -> &str;
        fn apply(&self, ctx: &Context, config: Value) -> Result<(), String>;
    }

    pub struct Context;
    impl Context {
        pub fn provide<T: Send + Sync + 'static>(
            &self,
            _name: &str,
            _value: Arc<T>,
            _bridge: Option<Arc<dyn ServiceBridge>>,
        ) -> Result<(), String> {
            Ok(())
        }
        pub fn effect_async<F>(&self, _dispose: F) -> Result<(), String>
        where
            F: FnOnce() -> BoxFuture<'static, ()> + Send + 'static,
        {
            Ok(())
        }
    }

    pub mod registries {
        pub type Signal = tokio::sync::watch::Receiver<bool>;
    }
}

#[path = "."] // nested #[path]s below are relative to this file's folder
pub mod plugins {
    #[path = "."] // nested #[path]s below are relative to this file's folder
    pub mod shell {
        #[path = "../../runtime/src/plugins/shell/collector.rs"]
        pub mod collector;
        #[path = "../../runtime/src/plugins/shell/signal.rs"]
        pub mod signal;
        #[path = "../../runtime/src/plugins/shell/subprocess.rs"]
        pub mod subprocess;
    }
}
