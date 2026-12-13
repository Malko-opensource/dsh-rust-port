//! Selection retained across cold Session activation.
use super::Fields;
use crate::{
    projection_cache::advance_model_selection,
    wire_records::port_call_config_36dc490ab4d6::T_LlmCallConfig,
};
use serde::Deserialize;
use serde_json::value::RawValue;

#[derive(Default)]
pub(super) struct Selection {
    state: Option<Box<RawValue>>,
    error: Option<String>,
}

impl Selection {
    pub(super) fn current(&self) -> Result<Option<T_LlmCallConfig>, String> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct State {
            pending: Option<T_LlmCallConfig>,
            last_used: Option<T_LlmCallConfig>,
        }

        if let Some(error) = &self.error {
            return Err(error.clone());
        }
        self.state
            .as_ref()
            .map(|raw| serde_json::from_str::<State>(raw.get()))
            .transpose()
            .map(|state| state.and_then(|state| state.pending.or(state.last_used)))
            .map_err(|error| error.to_string())
    }

    pub(super) fn apply(&mut self, name: &str, row: &Fields) {
        if matches!(name, "model/selection" | "request/header") && self.error.is_none() {
            match advance_model_selection(self.state.as_deref(), row.clone()) {
                Ok(state) => self.state = Some(state),
                Err(error) => self.error = Some(error),
            }
        }
    }
}
