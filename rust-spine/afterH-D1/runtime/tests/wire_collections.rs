use ported_runtime::{
    wire::{Never, WireMap, WireText},
    wire_records::port_types_22a48cfd3f08::T_AgentCancelCause,
};

#[test]
fn tagged_frames_use_the_last_tag_and_enforce_the_selected_payload() {
    let raw = r#"{"kind":"user","kind":"hook","reason":"\ud800"}"#;
    let extra = r#"{"\ud800":null,"kind":"user"}"#;
    assert!(serde_json::from_str::<T_AgentCancelCause>(extra).is_ok());
    let item: T_AgentCancelCause = serde_json::from_str(raw).unwrap();
    assert_eq!(
        serde_json::to_string(&item).unwrap(),
        r#"{"kind":"hook","reason":"\ud800"}"#
    );
    for invalid in [r#"{"kind":"hook"}"#, r#"{"kind":"unknown"}"#, "[]", "null"] {
        assert!(serde_json::from_str::<T_AgentCancelCause>(invalid).is_err());
    }
}

#[test]
fn nonempty_arrays_reject_missing_first_values_and_retain_member_encoding() {
    use ported_runtime::wire::NonEmpty;
    assert!(NonEmpty::<WireText>::from_vec(Vec::new()).is_none());
    for input in ["[]", "null", "{}", "[null]"] {
        assert!(serde_json::from_str::<NonEmpty<WireText>>(input).is_err(), "{input}");
    }
    let input=r#"["\ud800","ok"]"#;
    let parsed=serde_json::from_str::<NonEmpty<WireText>>(input).unwrap();
    assert_eq!(parsed.as_slice()[0].0, [0xd800]);
    assert_eq!(serde_json::to_string(&parsed).unwrap(),input);
}

#[test]
fn boolean_discriminators_select_exactly_one_patch_result_shape() {
    use ported_runtime::fs_patch::ApplyHunksResult;
    let source = r#"{"ok":false,"ok":true,"after":"\ud800"}"#;
    let value: ApplyHunksResult = serde_json::from_str(source).unwrap();
    assert_eq!(serde_json::to_string(&value).unwrap(), r#"{"ok":true,"after":"\ud800"}"#);
    for invalid in [r#"{"ok":true}"#, r#"{"ok":false,"after":"x"}"#,
        r#"{"ok":"true","after":""}"#, r#"{"ok":1,"after":""}"#, "[]"] {
        assert!(serde_json::from_str::<ApplyHunksResult>(invalid).is_err());
    }
}

#[test]
fn numeric_sync_kinds_follow_javascript_number_equality_without_coercing_other_types() {
    use ported_runtime::wire_records::port_protocol_eb2969ac2300::T_WireTextDocumentSyncKind as SyncKind;
    for (input,output) in [("-0","0"),("1.0","1"),("2e0","2")] {
        let value: SyncKind=serde_json::from_str(input).unwrap();
        assert_eq!(serde_json::to_string(&value).unwrap(),output);
    }
    for input in ["-1","0.5","3",r#""1""#,"true","null"] {
        assert!(serde_json::from_str::<SyncKind>(input).is_err());
    }
}

#[test]
fn object_keys_preserve_code_units_and_ecmascript_index_order() {
    let raw = r#"{"z":"first","4294967295":"s","2":"b","01":"a","\ud800":"v","1":"a","4294967294":"c","z":"last"}"#;
    let map: WireMap<WireText> = serde_json::from_str(raw).unwrap();
    assert_eq!(map.get(&[0xd800]), Some(&WireText::from("v")));
    assert_eq!(
        serde_json::to_string(&map).unwrap(),
        r#"{"1":"a","2":"b","4294967294":"c","z":"last","4294967295":"s","01":"a","\ud800":"v"}"#
    );
    assert!(serde_json::from_str::<WireMap<Never>>("{}").is_ok());
    assert!(serde_json::from_str::<WireMap<Never>>(r#"{"x":null}"#).is_err());
}

#[test]
fn follow_requests_preserve_selected_page_fields_and_absent_flags() {
    use ported_runtime::wire_records::port_types_bff8ad47a5fd::T_SessionFollowRequest;
    use serde_json::{from_value, json, to_value};
    let address = json!({"kind": "session", "sessionId": "s"});
    let minimum = json!({"address": address});
    let request: T_SessionFollowRequest = from_value(minimum.clone()).unwrap();
    assert_eq!(to_value(request).unwrap(), minimum);
    let full = json!({"address": address, "activate": false, "assistantStream": true,
        "maxMessages": 12, "turnWindow": {"minMessages": 2, "minTurns": 1}, "throughSeq": 100});
    let request: T_SessionFollowRequest = from_value(full).unwrap();
    let actual = to_value(request).unwrap();
    assert_eq!(actual["activate"], false);
    assert_eq!(actual["assistantStream"], true);
    assert_eq!(actual["maxMessages"].as_f64(), Some(12.0));
    assert_eq!(actual["turnWindow"]["minTurns"].as_f64(), Some(1.0));
    assert!(actual.get("throughSeq").is_none());
    for invalid in [json!({}), json!({"address": address, "activate": null}),
        json!({"address": address, "assistantStream": false}),
        json!({"address": address, "turnWindow": {"minTurns": 1}})] {
        assert!(from_value::<T_SessionFollowRequest>(invalid).is_err());
    }
}

#[test]
fn omitted_session_keys_do_not_reappear_when_records_are_serialized() {
    use ported_runtime::wire_records::port_spec_e4006d652bd2::T_SessionReadRecord;
    use ported_runtime::wire_records::port_types_bff8ad47a5fd::T_SessionProjectionChange;
    use serde_json::{from_value, json, to_value};
    let read: T_SessionReadRecord = from_value(json!({"completedTurn": 1, "readTurn": 0,
        "failed": false, "manualUnread": true, "sessionId": "s"})).unwrap();
    let value = to_value(read).unwrap();
    assert_eq!(value["manualUnread"], true);
    assert_eq!(value["completedTurn"].as_f64(), Some(1.0));
    assert!(value.get("sessionId").is_none());
    let projection: T_SessionProjectionChange = from_value(json!({"type": "projection",
        "seq": 7, "changes": [], "sessionId": "s"})).unwrap();
    let value = to_value(projection).unwrap();
    assert_eq!(value["seq"].as_f64(), Some(7.0));
    assert!(value.get("sessionId").is_none());
    assert!(from_value::<T_SessionProjectionChange>(json!({"type":"ready","seq":7,"changes":[]})).is_err());
}
