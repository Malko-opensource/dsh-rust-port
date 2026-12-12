//! Typed event names. A listener type is whatever the dispatching service
//! composes: synchronous `emit`, ordered async `serial`, or a `waterfall` that
//! passes a `next` continuation (vendor/cordis/src/events.ts).
use super::context::{Context, Effect};
use std::sync::Arc;

/// An event name and the listener type its dispatcher calls.
pub trait Event: 'static {
    const NAME: &'static str;
    type Listener: ?Sized + Send + Sync + 'static;
}

impl Context {
    /// Register a listener owned by this context's fiber.
    pub fn on<E: Event>(&self, listener: Arc<E::Listener>) -> Result<Effect, String> {
        self.on_with::<E>(listener, false)
    }

    /// Register a listener ahead of the existing ones (`ctx.on(name, cb, true)`).
    pub fn on_prepend<E: Event>(&self, listener: Arc<E::Listener>) -> Result<Effect, String> {
        self.on_with::<E>(listener, true)
    }

    fn on_with<E: Event>(&self, listener: Arc<E::Listener>, prepend: bool) -> Result<Effect, String> {
        self.add_hook(E::NAME, Arc::new(listener), prepend)
    }

    /// Current listeners of `E`, in dispatch order.
    pub fn listeners<E: Event>(&self) -> Vec<Arc<E::Listener>> {
        self.hooks(E::NAME)
            .into_iter()
            .filter_map(|hook| hook.downcast_ref::<Arc<E::Listener>>().cloned())
            .collect()
    }

    /// Whether `E` has any listener.
    pub fn handles<E: Event>(&self) -> bool {
        !self.hooks(E::NAME).is_empty()
    }
}
