//! `shared/cordis/observer.ts` for the native plugin runtime. The inspected plugin root is a
//! [`FiberSource`] the host hands to the inspector; the root reports every fiber install,
//! disposal and status change through [`fibers_changed`], which only marks the tree dirty.
//! One counted hub thread per running inspector then re-collects the records from that root
//! and republishes the Host Cordis tree. Like the original's microtask, a burst of changes
//! (one `Root::refresh`) usually coalesces into one publication; the worker may publish an
//! intermediate tree mid-burst, but the tree after the last change is always published.
//! Each running inspector observes only its own root, as the original observed only the root
//! it was applied to; several inspectors on different roots each get their own changes.

use super::cordis::FiberRecord;
use super::server::Hub;
use std::sync::{Arc, Condvar, Mutex, RwLock, Weak};

/// The inspected plugin root: every registered plugin fiber and the fiber that created it.
pub trait FiberSource: Send + Sync {
    fn fiber_records(&self) -> Vec<FiberRecord>;
}

#[derive(Default)]
struct Pending {
    dirty: bool,
    closed: bool,
}

pub(super) struct FiberPublisher {
    source: Weak<dyn FiberSource>,
    pending: Mutex<Pending>,
    signal: Condvar,
    /// Collect-then-publish runs under this lock, so a later collection always lands last.
    publishing: Mutex<()>,
}

static INSTALLED: RwLock<Vec<Arc<FiberPublisher>>> = RwLock::new(Vec::new());

fn same_source(installed: &Weak<dyn FiberSource>, source: &dyn FiberSource) -> bool {
    Weak::as_ptr(installed).cast::<()>() == (source as *const dyn FiberSource).cast::<()>()
}

/// Report a plugin fiber change on `source`. It does nothing unless a running inspector
/// inspects this root; the records are collected later on the inspector's publisher thread,
/// so this may be called while the root's fiber list is locked.
pub fn fibers_changed(source: &dyn FiberSource) {
    let Ok(installed) = INSTALLED.read() else { return };
    for publisher in installed.iter().filter(|publisher| same_source(&publisher.source, source)) {
        let Ok(mut pending) = publisher.pending.lock() else { continue };
        if pending.closed {
            continue;
        }
        pending.dirty = true;
        publisher.signal.notify_one();
    }
}

impl FiberPublisher {
    /// Collect the root's current records and publish them (no-op once the root is gone).
    pub(super) fn publish(&self, hub: &Arc<Hub>) -> Result<(), String> {
        let _turn = self.publishing.lock().map_err(|_| "inspector: fiber publisher poisoned".to_string())?;
        let Some(source) = self.source.upgrade() else { return Ok(()) };
        let records = source.fiber_records();
        drop(source);
        super::InspectorService { hub: hub.clone() }.publish_fibers(&records)
    }
}

/// Start the counted publisher thread for `hub` and route [`fibers_changed`] for `source` to
/// it. Shutdown waits for the thread with the hub's other threads.
pub(super) fn install(hub: &Arc<Hub>, source: Weak<dyn FiberSource>) -> Result<Arc<FiberPublisher>, String> {
    let publisher = Arc::new(FiberPublisher {
        source,
        pending: Mutex::new(Pending::default()),
        signal: Condvar::new(),
        publishing: Mutex::new(()),
    });
    let worker = publisher.clone();
    let weak_hub = Arc::downgrade(hub);
    let started = super::server::spawn(hub, move || loop {
        {
            let Ok(mut pending) = worker.pending.lock() else { return };
            while !pending.dirty && !pending.closed {
                pending = match worker.signal.wait(pending) {
                    Ok(guard) => guard,
                    Err(_) => return,
                };
            }
            if pending.closed {
                return;
            }
            pending.dirty = false;
        }
        let Some(hub) = weak_hub.upgrade() else { return };
        // A failed snapshot leaves the previous tree in place, as a throwing collector did.
        let _ = worker.publish(&hub);
    });
    if !started {
        return Err("inspector: the Host Cordis publisher thread could not start".into());
    }
    if let Ok(mut installed) = INSTALLED.write() {
        installed.push(publisher.clone());
    }
    Ok(publisher)
}

/// Stop `publisher` and unroute it.
pub(super) fn uninstall(publisher: &Arc<FiberPublisher>) {
    if let Ok(mut installed) = INSTALLED.write() {
        installed.retain(|current| !Arc::ptr_eq(current, publisher));
    }
    if let Ok(mut pending) = publisher.pending.lock() {
        pending.closed = true;
        pending.dirty = false;
    }
    publisher.signal.notify_all();
}
