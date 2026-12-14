//! The [`Recomposer`] over the spine's live Loader (ask 51): app-boot's
//! `readProfilePatches` + `recomposeProfile` for a running port profile.
//!
//! - `prepare` composes the profile tree again from its layers (bundles,
//!   profile patch, home patch, each `--patch` overlay), through the
//!   launcher's `compose` function; a read failure stops the reconciliation
//!   before anything changes.
//! - `recompose` applies the rows to the [`LiveLoader`]: unchanged entries
//!   keep their fibers, changed ones restart once the old fibers settled,
//!   new ones start, removed or disabled ones stop. Mount errors, rows without a runtime and required
//!   entries left inactive are reported as the reconciliation's warnings.
//! - `loaded_modules` is the launcher's: `Some(vec![])` for a native-only
//!   process (no module file can change under a running plugin), `None` when
//!   JavaScript plugins run whose module cache cannot be inspected.
use std::sync::Arc;

use serde_json::Value;

use super::{Prepared, ProfileFacts, Recomposer, Recomposition};
use crate::plugin_host::loader::LiveLoader;
use crate::plugin_host::BoxFuture;

/// Compose the profile's current rows (expressions unevaluated).
pub type ComposeRows = Arc<dyn Fn(&ProfileFacts) -> Result<Vec<Value>, String> + Send + Sync>;
/// The loaded `file:` modules, or `None` when they cannot be inspected.
pub type LoadedModules = Arc<dyn Fn() -> Option<Vec<String>> + Send + Sync>;

pub struct LiveRecomposer {
    loader: Arc<LiveLoader>,
    compose: ComposeRows,
    modules: LoadedModules,
}

impl LiveRecomposer {
    pub fn new(loader: Arc<LiveLoader>, compose: ComposeRows, modules: LoadedModules) -> Self {
        Self { loader, compose, modules }
    }

    /// A process whose plugins are all native: nothing to compare.
    pub fn native(loader: Arc<LiveLoader>, compose: ComposeRows) -> Self {
        Self::new(loader, compose, Arc::new(|| Some(Vec::new())))
    }
}

impl Recomposer for LiveRecomposer {
    fn prepare(&self, profile: &ProfileFacts) -> Result<Prepared, String> {
        Ok(Prepared(Box::new((self.compose)(profile)?)))
    }

    fn loaded_modules(&self) -> Option<Vec<String>> {
        (self.modules)()
    }

    fn recompose(&self, prepared: Prepared, required_ids: Vec<String>) -> BoxFuture<'static, Result<Recomposition, String>> {
        let rows = match prepared.0.downcast::<Vec<Value>>() {
            Ok(rows) => *rows,
            Err(_) => return Box::pin(async { Err("profile recomposition received foreign layers".to_owned()) }),
        };
        let settled = self.loader.clone().recompose_settled(rows, required_ids);
        Box::pin(async move {
            let outcome = settled.await;
            let mut warnings = outcome.errors;
            warnings.extend(outcome.unsupported.into_iter().map(|row| format!("not started: {row}")));
            warnings.extend(outcome.warnings);
            Ok(Recomposition { warnings, restart_reason: None })
        })
    }
}
