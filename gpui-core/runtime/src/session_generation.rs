//! Adjacent Session generation transformations.
mod historical_input;
pub mod system_message_fields;
pub mod tool_results;
pub mod message_owners;
pub mod retired_syntax;
mod legacy_dispositions;
mod v0_normalization;
mod v1_rows;
mod v1_stream;
mod v2_rows;
mod v3_catalog;
mod v3_events;
mod v3_messages;
mod v3_rows;
mod v4_admission;
mod v4_relationships;

pub(crate) use historical_input::HistoricalLog;
pub(crate) use v1_rows::V1Log;
pub(crate) use v1_stream::Stream as AssistantStreamAccumulator;
pub(crate) use v2_rows::{assert_v2_rows, convert_v2_rows};
pub use v3_catalog::HistoricalChild;
pub use v3_rows::{convert_v3_rows, V3Rows};
pub(crate) fn is_released_v3_event(kind: &str) -> bool {
    v3_events::EVENT_TYPES.contains(&kind)
}

/// Restore and validate a detached V4 log before generation publication.
pub(crate) fn restore_v4_log(
    header: &crate::session_files::Header,
    cut: usize,
    events: &[String],
) -> Result<crate::session_history::Snapshot, String> {
    let snapshot = v4_admission::restore_v4_admission(header, cut, events)?;
    v4_relationships::validate(events)?;
    Ok(snapshot)
}

use crate::{session_history::Fields, wire::WireText};
use serde::{de::DeserializeOwned, Serialize};
use serde_json::value::{to_raw_value, RawValue};

fn object(value: &RawValue) -> Result<Fields, String> {
    if !value.get().trim_start().starts_with('{') {
        return Err("Expected a Session JSON object".into());
    }
    serde_json::from_str(value.get()).map_err(|error| error.to_string())
}

fn required<'a>(fields: &'a Fields, key: &str) -> Result<&'a RawValue, String> {
    fields
        .get(key)
        .map(Box::as_ref)
        .ok_or_else(|| format!("Missing Session field {key}"))
}

fn read<T: DeserializeOwned>(fields: &Fields, key: &str) -> Result<T, String> {
    serde_json::from_str(required(fields, key)?.get()).map_err(|error| error.to_string())
}

fn text(fields: &Fields, key: &str) -> Option<WireText> {
    read(fields, key).ok()
}

fn is(fields: &Fields, key: &str, value: &str) -> bool {
    text(fields, key).is_some_and(|text| text.0.into_iter().eq(value.encode_utf16()))
}

fn set(fields: &mut Fields, key: &str, value: impl Serialize) -> Result<(), String> {
    fields.insert(
        key.into(),
        to_raw_value(&value).map_err(|error| error.to_string())?,
    );
    Ok(())
}

fn namespaced(prefix: &str, value: &WireText) -> WireText {
    let mut result = WireText::from(prefix);
    result.0.extend(value.0.iter().copied());
    result
}
