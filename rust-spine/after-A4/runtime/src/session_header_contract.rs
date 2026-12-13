// Generated from the installed codec catalog and adjacent released header migrations.
pub const CURRENT: u64 = 4;
const OLD_REQUIRED: &[&[u16]] = &[&[116u16, 121u16, 112u16, 101u16], &[118u16, 101u16, 114u16, 115u16, 105u16, 111u16, 110u16], &[105u16, 100u16], &[99u16, 114u16, 101u16, 97u16, 116u16, 101u16, 100u16, 65u16, 116u16], &[100u16, 101u16, 108u16, 101u16, 103u16, 97u16, 116u16, 105u16, 111u16, 110u16, 68u16, 101u16, 112u16, 116u16, 104u16]];
const OLD_OPTIONAL: &[&[u16]] = &[&[99u16, 119u16, 100u16], &[112u16, 97u16, 114u16, 101u16, 110u16, 116u16, 83u16, 101u16, 115u16, 115u16, 105u16, 111u16, 110u16], &[115u16, 101u16, 101u16, 100u16, 76u16, 101u16, 110u16, 103u16, 116u16, 104u16], &[111u16, 114u16, 105u16, 103u16, 105u16, 110u16], &[97u16, 103u16, 101u16, 110u16, 116u16, 80u16, 114u16, 101u16, 115u16, 101u16, 116u16]];
const MODERN_REQUIRED: &[&str] = &["type", "version", "id", "createdAt", "isSeeded", "delegationDepth"];
const MODERN_OPTIONAL: &[&str] = &["cwd", "parentSession", "origin", "agentPreset"];
fn advance(header: &mut Header) {
    match header.version {
    0 => {
        header.version = 1;
    }
    1 => {
        header.version = 2;
    }
    2 => {
        if header.agent_preset.as_ref().is_some_and(|value| value.0.iter().copied().eq("code".encode_utf16())) {
            header.agent_preset = Some(WireText::from("ptc"));
        }
        header.version = 3;
    }
    3 => {
        header.version = 4;
    }
    _ => unreachable!("only registered historical versions are advanced"),
    }
}

#[allow(non_snake_case)]
pub fn f_releasedV0Record<'a>(value: Option<JsonRef<'a>>, label: &WireText) -> Result<ReleasedRecord<'a>, crate::error_classes::NativeError> {
    if let Some(record) = value.filter(|v| crate::session_format_json::is_object(*v)) { return Ok(ReleasedRecord(record)); }
    let mut message = Vec::new();
    message.extend_from_slice(&label.0);
    message.extend_from_slice(&[32u16, 109u16, 117u16, 115u16, 116u16, 32u16, 98u16, 101u16, 32u16, 97u16, 32u16, 74u16, 83u16, 79u16, 78u16, 32u16, 111u16, 98u16, 106u16, 101u16, 99u16, 116u16]);
    return Err(crate::error_classes::port_error_2b1f39772361::SessionFormatError(Some(&WireText(message)), None));
}
#[allow(non_snake_case)]
pub fn f_assertReleasedV0Keys(record: ReleasedRecord<'_>, required: &[&[u16]], optional: Option<&[&[u16]]>, label: &WireText) -> Result<(), crate::error_classes::NativeError> {
    let allowed: std::collections::HashSet<&[u16]> = required.iter().chain(optional.unwrap_or_default()).copied().collect();
    if let Some(key) = record.0.keys().expect("validated record").into_iter().map(|key| key.0.as_slice()).find(|key| !allowed.contains(key)) {
        let mut message = Vec::new();
        message.extend_from_slice(&label.0);
        message.extend_from_slice(&[32u16, 104u16, 97u16, 115u16, 32u16, 117u16, 110u16, 101u16, 120u16, 112u16, 101u16, 99u16, 116u16, 101u16, 100u16, 32u16, 109u16, 101u16, 109u16, 98u16, 101u16, 114u16, 32u16]);
        message.extend(crate::js_text::to_json(key).expect("UTF-16 key").get().encode_utf16());
        return Err(crate::error_classes::port_error_2b1f39772361::SessionFormatError(Some(&WireText(message)), None));
    }
    if let Some(key) = required.iter().copied().find(|key| record.0.field(key).is_none()) {
        let mut message = Vec::new();
        message.extend_from_slice(&label.0);
        message.extend_from_slice(&[32u16, 108u16, 97u16, 99u16, 107u16, 115u16, 32u16, 114u16, 101u16, 113u16, 117u16, 105u16, 114u16, 101u16, 100u16, 32u16, 109u16, 101u16, 109u16, 98u16, 101u16, 114u16, 32u16]);
        message.extend(crate::js_text::to_json(key).expect("UTF-16 key").get().encode_utf16());
        return Err(crate::error_classes::port_error_2b1f39772361::SessionFormatError(Some(&WireText(message)), None));
    }
    Ok(())
}
/// Expand a physical event reference list after the reader verifies its sequence.
pub(crate) fn decode_sequence_ranges(value: JsonRef<'_>, limit: usize) -> Result<Vec<usize>, crate::error_classes::NativeError> {
    let entries = value.items().ok_or_else(|| crate::error_classes::port_error_2b1f39772361::SessionFormatError(Some(&crate::wire::WireText::from("sourceEventSeqs must be an array")), None))?;
    let mut output = Vec::new();
    let mut ranged = false;
    for entry in entries {
        let Some(mut pair) = entry.items() else {
            output.push(crate::session_format_json::count(Some(entry), &crate::wire::WireText::from("sourceEventSeqs member").0)?);
            continue;
        };
        if pair.len() != 2 { return Err(crate::error_classes::port_error_2b1f39772361::SessionFormatError(Some(&crate::wire::WireText::from("sourceEventSeqs range must be a [start, end] pair")), None)); }
        let first = crate::session_format_json::count(pair.next(), &crate::wire::WireText::from("sourceEventSeqs range start").0)?;
        let last = crate::session_format_json::count(pair.next(), &crate::wire::WireText::from("sourceEventSeqs range end").0)?;
        if first > last || last >= limit as u64 || output.len() > limit || last - first + 1 > (limit - output.len()) as u64 {
            return Err(crate::error_classes::port_error_2b1f39772361::SessionFormatError(Some(&crate::wire::WireText::from("sourceEventSeqs range exceeds its event seq")), None));
        }
        output.extend(first..=last);
        ranged = true;
    }
    let mut seen = std::collections::HashSet::new();
    for &item in &output {
        if item >= limit as u64 || !seen.insert(item) { return Err(crate::error_classes::port_error_2b1f39772361::SessionFormatError(Some(&crate::wire::WireText::from("sourceEventSeqs ranges must contain unique earlier seqs")), None)); }
    }
    if ranged && output.windows(2).any(|pair| pair[1] <= pair[0]) { return Err(crate::error_classes::port_error_2b1f39772361::SessionFormatError(Some(&crate::wire::WireText::from("sourceEventSeqs ranges must be strictly increasing")), None)); }
    Ok(output.into_iter().map(|item| item as usize).collect())
}
