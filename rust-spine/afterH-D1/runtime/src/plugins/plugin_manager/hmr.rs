//! The optional `hmr` service the manager drives (`@deepseek-ai/dsh-hmr`,
//! packages/boot/hmr, not ported yet): `runExclusive` and
//! `reconcileProfile`. The manager takes both HMR branches of the original;
//! while no `hmr` service is provided, every change follows the
//! no-HMR branch (`restart-required` / `no-hmr`).
use crate::plugin_host::BoxFuture;

/// Service name.
pub const HMR: &str = "hmr";

/// What `hmr.reconcileProfile(requiredIds)` answered.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reconciled {
    /// Pre-existing inactive entries the operation left as they were.
    pub warnings: Vec<String>,
    /// Reasons of changes waiting for a restart, in order (`pending[].reason`).
    pub pending: Vec<String>,
    pub restart_reason: Option<String>,
}

/// The parts of the HMR service the manager calls.
pub trait Hmr: Send + Sync {
    /// `runExclusive(job)`: run `job` with exclusive use of the reload
    /// lifecycle; fails without running it once HMR is disposed.
    fn run_exclusive<'a>(&'a self, job: BoxFuture<'a, ()>) -> BoxFuture<'a, Result<(), String>>;
    /// Recompose the live profile; `required_ids` must start. Called only
    /// inside `run_exclusive`.
    fn reconcile_profile(&self, required_ids: Vec<String>) -> BoxFuture<'static, Result<Reconciled, String>>;
}

/// The value provided under [`HMR`].
pub struct HmrService(pub std::sync::Arc<dyn Hmr>);
