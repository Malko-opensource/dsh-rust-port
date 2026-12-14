use super::*;
use crate::error_classes::{NativeCause, NativeError};
use std::{error::Error, io};

fn observed_cause(value: &NativeCause) -> Option<BackendFailure> {
    if let Some(v) = value.downcast_ref::<BackendFailure>() {
        return Some(v.clone());
    }
    if let Some(v) = value.downcast_ref::<WireText>() {
        return Some(BackendFailure::string(v.clone()));
    }
    if let Some(rows) = value.downcast_ref::<Vec<String>>() {
        return Some(BackendFailure::array(
            rows.iter().map(|s| text(s)).collect(),
        ));
    }
    if let Some(rows) = value.downcast_ref::<Vec<WireText>>() {
        return Some(BackendFailure::array(
            rows.iter().cloned().map(BackendFailure::string).collect(),
        ));
    }
    if let Some(reason) = value.downcast_ref::<crate::atomic_write::AbortReason>() {
        if let Some(v) = reason.value.downcast_ref::<BackendFailure>() {
            return Some(v.clone());
        }
        if let Some(v) = reason.value.downcast_ref::<NativeError>() {
            return Some(BackendFailure::from_native(v));
        }
        if let Some(v) = reason.value.downcast_ref::<io::Error>() {
            return Some(BackendFailure::from_native(v));
        }
        if let Some(v) = reason.value.downcast_ref::<serde_json::Value>() {
            return serde_json::value::to_raw_value(v)
                .ok()
                .and_then(|r| BackendFailure::from_json(&r).ok());
        }
        return Some(if reason.is_error {
            BackendFailure::error(&reason.message)
        } else {
            text(&reason.message)
        });
    }
    if let Some(v) = value.downcast_ref::<String>() {
        return Some(text(v));
    }
    if let Some(v) = value.downcast_ref::<&'static str>() {
        return Some(text(v));
    }
    if let Some(v) = value.downcast_ref::<bool>() {
        return Some(BackendFailure::boolean(*v));
    }
    if let Some(v) = value.downcast_ref::<f64>() {
        return Some(BackendFailure::number(*v));
    }
    macro_rules! number {($($t:ty),*)=>{$(if let Some(v)=value.downcast_ref::<$t>(){return Some(BackendFailure::number(*v as f64));})*}}
    number!(u8, u16, u32, u64, usize, i8, i16, i32, i64, isize, f32);
    if let Some(v) = value.downcast_ref::<Box<RawValue>>() {
        return BackendFailure::from_json(v).ok();
    }
    if let Some(v) = value.downcast_ref::<serde_json::Value>() {
        return serde_json::value::to_raw_value(v)
            .ok()
            .and_then(|r| BackendFailure::from_json(&r).ok());
    }
    if let Some(v) = value.downcast_ref::<crate::wire_json::WireJson>() {
        return serde_json::value::to_raw_value(v)
            .ok()
            .and_then(|r| BackendFailure::from_json(&r).ok());
    }
    if value.downcast_ref::<()>().is_some() {
        return Some(BackendFailure::undefined());
    }
    None
}
impl BackendFailure {
    /// Copy the actual borrowed error chain before native teardown. Rust error types without an
    /// observed stack retain their name, message, properties and cause; no JS frames are synthesized.
    pub fn from_native(error: &(dyn Error + 'static)) -> Self {
        if let Some(value) = error.downcast_ref::<Self>() {
            return value.clone();
        }
        let mut seen: Vec<&(dyn Error + 'static)> = vec![];
        let mut nodes = Vec::new();
        let mut next = Some(error);
        while let Some(cause) = next.take() {
            seen.push(cause);
            let mut data = if let Some(n) = cause.downcast_ref::<NativeError>() {
                let mut e = ErrorData::new(n.class, n.name(), n.message.clone());
                e.fields = n
                    .fields
                    .iter()
                    .map(|(k, v)| {
                        (
                            WireText::from(*k),
                            Link::External(
                                v.as_ref()
                                    .map_or_else(Self::undefined, |s| Self::string(s.clone())),
                            ),
                        )
                    })
                    .collect();
                if let Some(c) = n.cause.as_ref() {
                    e.cause = observed_cause(c).map(Link::External);
                }
                e
            } else {
                let mut e = ErrorData::new(
                    "Error",
                    WireText::from("Error"),
                    WireText(units(&cause.to_string())),
                );
                if let Some(code) = cause
                    .downcast_ref::<io::Error>()
                    .and_then(io::Error::raw_os_error)
                {
                    e.fields.push((
                        WireText::from("osError"),
                        Link::External(Self::number(code as f64)),
                    ));
                }
                e
            };
            let source = cause
                .downcast_ref::<io::Error>()
                .and_then(|e| e.get_ref())
                .map(|e| e as &(dyn Error + 'static))
                .or_else(|| cause.source())
                .or_else(|| {
                    cause
                        .downcast_ref::<NativeError>()
                        .and_then(|n| n.cause.as_ref())
                        .and_then(|c| c.downcast_ref::<io::Error>())
                        .map(|e| e as &(dyn Error + 'static))
                });
            if let Some(source) = source {
                if let Some(v) = source.downcast_ref::<Self>() {
                    data.cause = Some(Link::External(v.clone()));
                } else if let Some(i) = seen.iter().position(|&x| std::ptr::eq(x, source)) {
                    data.cause = Some(Link::Local(i));
                } else {
                    data.cause = Some(Link::Local(nodes.len() + 1));
                    next = Some(source);
                }
            }
            nodes.push(Node::Error(Box::new(data)));
        }
        Self {
            nodes: Arc::new(nodes),
            index: 0,
        }
    }
}
