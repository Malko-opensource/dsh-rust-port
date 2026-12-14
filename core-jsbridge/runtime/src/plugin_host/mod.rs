//! Native plugin host shared by every profile front end (SDK, headless, ACP,
//! desktop).
//!
//! Design note (original 841f76d → Rust):
//! - `vendor/cordis` (Context, Fiber, ReflectService, EventsService) is the
//!   dependency container of the original runtime. Rust: [`Context`] is a
//!   fiber-bound handle on a shared [`Root`]; services are provided under a
//!   name and an isolation label ([`Context::provide`]), injected by name
//!   ([`Inject`]), and owned by the providing fiber, so unloading a fiber
//!   withdraws its services, listeners, effects and child fibers in reverse
//!   order. A fiber whose required injections are missing stays pending and
//!   activates when they appear; it unloads when one disappears.
//! - Events (`ctx.on` / `emit` / `serial` / `waterfall`) are typed by an
//!   [`Event`] marker whose listener type the dispatching service composes.
//! - `vendor/loader` (Entry, EntryGroup, isolate) mounts the composed profile
//!   tree: [`loader::mount`] keeps each row's id, scope (`isolate`), extra
//!   injections and raw configuration. `disabled` guards evaluate when the
//!   entry mounts; configuration `!!js` expressions evaluate when the fiber
//!   activates, after its injections resolve ([`expr`]). A failed
//!   expression never enables or configures a row: the entry does not start.
//! - Registries the original plugins provide as services (`tools`,
//!   `commands`, `systemPrompt`, `skills`, `llm`) live in [`registries`];
//!   the package plugins that provide them are in `crate::plugins`.
pub mod context;
pub mod events;
pub mod expr;
pub mod fiber;
pub mod gateway;
pub mod initiator;
pub mod invocation;
pub mod loader;
pub mod registries;
pub mod remote_error;
pub mod remote_stream;

pub use context::{Context, Effect, Root, RootFacts, ServiceBridge};
pub use events::Event;
pub use fiber::{ConfigUpdate, Fiber, FiberState, Inject, Plugin};
pub use initiator::Initiator;
pub use invocation::Invocation;

/// A boxed, sendable future.
pub type BoxFuture<'a, T> = std::pin::Pin<Box<dyn std::future::Future<Output = T> + Send + 'a>>;
