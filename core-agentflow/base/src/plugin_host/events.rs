//! Typed event names. A listener type is whatever the dispatching service
//! composes: synchronous `emit`, ordered async `serial`, or a `waterfall` that
//! passes a `next` continuation (vendor/cordis/src/events.ts).
use super::context::{Context, Effect};

/// Whether a `bail` dispatch stops at this result: any value other than
/// `undefined`, `null` or `false` (vendor/cordis/src/events.ts), so `0` and
/// `""` stop it too. `serial` dispatch awaits listeners in order and stops
/// at the first error.
pub fn bail_stops(result: Option<&serde_json::Value>) -> bool {
    !matches!(result, None | Some(serde_json::Value::Null) | Some(serde_json::Value::Bool(false)))
}
use std::sync::Arc;

/// An event name and the listener type its dispatcher calls.
pub trait Event: 'static {
    const NAME: &'static str;
    type Listener: ?Sized + Send + Sync + 'static;
}

impl Context {
    /// Register a listener owned by this context's fiber.
    pub fn on<E: Event>(&self, listener: Arc<E::Listener>) -> Result<Effect, String> {
        crate::debug_assert_host_thread!();
        self.on_with::<E>(listener, false)
    }

    /// Register a listener ahead of the existing ones (`ctx.on(name, cb, true)`).
    pub fn on_prepend<E: Event>(&self, listener: Arc<E::Listener>) -> Result<Effect, String> {
        crate::debug_assert_host_thread!();
        self.on_with::<E>(listener, true)
    }

    fn on_with<E: Event>(
        &self,
        listener: Arc<E::Listener>,
        prepend: bool,
    ) -> Result<Effect, String> {
        self.add_hook(E::NAME, Arc::new(listener), prepend)
    }

    /// Current listeners of `E`, in dispatch order, for an event without a
    /// receiver.
    pub fn listeners<E: Event>(&self) -> Vec<Arc<E::Listener>> {
        crate::debug_assert_host_thread!();
        Self::typed::<E>(self.hooks(E::NAME, None))
    }

    /// Listeners of `E` for an event about `receiver` (an agent id): those
    /// registered without a receiver and those scoped to it.
    pub fn listeners_for<E: Event>(&self, receiver: &str) -> Vec<Arc<E::Listener>> {
        crate::debug_assert_host_thread!();
        Self::typed::<E>(self.hooks(E::NAME, Some(receiver)))
    }

    fn typed<E: Event>(hooks: Vec<Arc<super::context::AnyValue>>) -> Vec<Arc<E::Listener>> {
        hooks
            .into_iter()
            .filter_map(|hook| hook.downcast_ref::<Arc<E::Listener>>().cloned())
            .collect()
    }

    /// Listeners of `E` registered by the fiber `fiber` itself (a Cordis
    /// emit whose `Context.filter` is `owner.fiber === fiber`).
    pub fn listeners_owned<E: Event>(&self, fiber: u64) -> Vec<Arc<E::Listener>> {
        crate::debug_assert_host_thread!();
        Self::typed::<E>(self.hooks_owned(E::NAME, fiber))
    }

    /// Whether `E` has any listener.
    pub fn handles<E: Event>(&self) -> bool {
        !self.hooks(E::NAME, None).is_empty()
    }
}

/// The continuation a waterfall listener calls to run the rest of the chain.
pub type Next<O> = Box<dyn FnOnce() -> crate::plugin_host::BoxFuture<'static, Result<O, String>> + Send>;

/// A waterfall listener: it may transform the input's outcome, call `next`,
/// or answer without it.
pub type Waterfall<I, O> =
    dyn Fn(Arc<I>, Next<O>) -> crate::plugin_host::BoxFuture<'static, Result<O, String>> + Send + Sync;

/// Run a waterfall: the first listener is outermost and `inner` is the
/// default at the end of the chain.
pub fn waterfall<I: Send + Sync + 'static, O: 'static>(
    listeners: Vec<Arc<Waterfall<I, O>>>,
    input: Arc<I>,
    inner: Next<O>,
) -> crate::plugin_host::BoxFuture<'static, Result<O, String>> {
    crate::debug_assert_host_thread!();
    let mut next = inner;
    for listener in listeners.into_iter().rev() {
        let input = input.clone();
        let rest = next;
        next = Box::new(move || listener(input, rest));
    }
    next()
}

/// `loader/volatile-update` (vendor/loader config/entry.ts `_commitVolatile`,
/// ask 56): an active fiber took a config change that touched only its
/// volatile values (see [`super::Plugin::volatile_paths`]) in place, without
/// a restart. Delivered only to listeners its own fiber registered, with the
/// volatile paths whose value changed and the fiber's new resolved config.
pub struct LoaderVolatileUpdate;
impl Event for LoaderVolatileUpdate {
    const NAME: &'static str = "loader/volatile-update";
    type Listener = dyn Fn(&[Vec<String>], &serde_json::Value) + Send + Sync;
}

/// `internal/config` as a validator (cordis `Fiber.resolveConfig`): checks
/// a candidate resolved config of the listener's own fiber before a
/// volatile update commits it. An `Err` leaves the running values
/// unchanged (the update is logged and skipped, not restarted).
pub struct InternalConfig;
impl Event for InternalConfig {
    const NAME: &'static str = "internal/config";
    type Listener = dyn Fn(&serde_json::Value) -> Result<(), String> + Send + Sync;
}
