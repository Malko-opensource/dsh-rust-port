//! Live tool values belong to the exact session writer and never enter its history.
use indexmap::IndexMap;
use serde_json::value::RawValue;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, Weak},
};
use tokio::sync::watch;

type Frame = Option<Arc<RawValue>>;
type Channel = watch::Sender<Frame>;

#[derive(Default)]
struct State {
    disposed: bool,
    values: IndexMap<u64, Arc<RawValue>>,
    listeners: HashMap<u64, Weak<Channel>>,
}

pub(super) struct ToolResults {
    max: usize,
    state: Mutex<State>,
}

impl ToolResults {
    pub(super) fn new(max: usize) -> Self {
        Self {
            max,
            state: Mutex::default(),
        }
    }

    pub(super) fn record(&self, seq: u64, value: Box<RawValue>) {
        let mut state = self.state.lock().unwrap();
        if state.disposed {
            return;
        }
        let value = Arc::from(value);
        state.values.insert(seq, Arc::clone(&value));
        if let Some(listener) = state.listeners.get(&seq).and_then(Weak::upgrade) {
            listener.send_replace(Some(value));
        }
        if state.values.len() > self.max {
            if let Some((oldest, _)) = state.values.shift_remove_index(0) {
                if let Some(listener) = state.listeners.get(&oldest).and_then(Weak::upgrade) {
                    listener.send_replace(None);
                }
            }
        }
    }

    pub(super) fn watch(&self, seq: u64) -> ToolResultWatch {
        let mut state = self.state.lock().unwrap();
        state.listeners.retain(|_, entry| entry.strong_count() > 0);
        if state.disposed {
            return ToolResultWatch::cold();
        }
        let sender = state
            .listeners
            .get(&seq)
            .and_then(Weak::upgrade)
            .unwrap_or_else(|| {
                let (sender, _) = watch::channel(state.values.get(&seq).cloned());
                let sender = Arc::new(sender);
                state.listeners.insert(seq, Arc::downgrade(&sender));
                sender
            });
        ToolResultWatch::new(sender)
    }

    pub(super) fn dispose(&self) {
        let mut state = self.state.lock().unwrap();
        state.disposed = true;
        state.values.clear();
        for sender in state
            .listeners
            .drain()
            .filter_map(|(_, sender)| sender.upgrade())
        {
            sender.send_replace(None);
        }
    }
}

pub(crate) struct ToolResultWatch {
    // A disposed or cold Session yields absence, then stays idle until the Peer closes.
    _sender: Arc<Channel>,
    values: watch::Receiver<Frame>,
}

impl ToolResultWatch {
    fn new(sender: Arc<Channel>) -> Self {
        let mut values = sender.subscribe();
        values.mark_changed();
        Self {
            _sender: sender,
            values,
        }
    }

    pub(crate) fn cold() -> Self {
        Self::new(Arc::new(watch::channel(None).0))
    }

    pub(crate) async fn next(&mut self) -> Option<String> {
        self.values.changed().await.ok()?;
        let current = self.values.borrow_and_update();
        Some(match current.as_ref() {
            Some(value) => format!(r#"{{"available":true,"value":{}}}"#, value.get()),
            None => r#"{"available":false}"#.into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[tokio::test]
    async fn retains_null_and_drops_oldest_only_inside_its_session() {
        let first = ToolResults::new(1);
        let next = ToolResults::new(1);
        let mut following = first.watch(9);
        let mut cold = next.watch(9);
        assert_eq!(
            following.next().await.as_deref(),
            Some(r#"{"available":false}"#)
        );
        first.record(9, RawValue::from_string("null".into()).unwrap());
        assert_eq!(
            following.next().await.as_deref(),
            Some(r#"{"available":true,"value":null}"#)
        );
        assert_eq!(cold.next().await.as_deref(), Some(r#"{"available":false}"#));
        first.record(10, RawValue::from_string("[]".into()).unwrap());
        assert_eq!(
            following.next().await.as_deref(),
            Some(r#"{"available":false}"#)
        );
        first.dispose();
        assert_eq!(
            following.next().await.as_deref(),
            Some(r#"{"available":false}"#)
        );
        assert!(tokio::time::timeout(Duration::from_millis(5), cold.next())
            .await
            .is_err());
    }
}
