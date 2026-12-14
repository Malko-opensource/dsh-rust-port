use super::*;

#[test]
fn history_and_document_generations_bind_single_use_invocations() {
    let requests = Requests::default();
    let epoch = requests.epoch();
    assert!(requests.begin(epoch, Endpoint::Render, None, None).is_err());
    assert!(requests
        .begin(epoch, Endpoint::Read, Some(7), Some("selected".into()))
        .is_err());
    assert!(requests.open_history(epoch, 7));
    let id = requests
        .begin(epoch, Endpoint::Read, Some(7), Some("selected".into()))
        .unwrap();
    let token = requests.start(&id).unwrap();
    assert!(requests.start(&id).is_err());
    requests.close_history(7);
    assert!(token.signal.is_cancelled());
    assert!(!requests.finish(&id));
    assert!(requests
        .begin(epoch, Endpoint::Stat, Some(7), Some("selected".into()))
        .is_err());

    let id = requests
        .begin(epoch, Endpoint::Generation, None, None)
        .unwrap();
    let generation = requests.start(&id).unwrap();
    requests.reset();
    assert!(!requests.open_history(epoch, 7));
    assert!(requests
        .begin(epoch, Endpoint::Generation, None, None)
        .is_err());
    assert!(generation.signal.is_cancelled());
    let next = requests.epoch();
    let id = requests
        .begin(next, Endpoint::Generation, None, None)
        .unwrap();
    requests.end(&id);
    requests.end(&id);
    assert!(requests.start(&id).is_err());
}

#[test]
fn only_declared_document_calls_and_wire_scope_names_are_admitted() {
    assert!(Endpoint::parse("workspaceFiles/delete").is_err());
    assert!(Endpoint::parse("officeKit/convert").is_err());
    assert!(args::<StatArgs>(Endpoint::Stat, r#"{"sessionId":"s","path":"test.docx"}"#).is_err());
    assert!(args::<StatArgs>(
        Endpoint::Stat,
        r#"{"workspaceFileScopeId":"s","workspaceRoot":"/","path":"test.docx"}"#
    )
    .is_err());
    assert!(args::<RenderArgs>(
        Endpoint::Render,
        r#"{"workspaceFileScopeId":"s","path":"f","priority":"other"}"#
    )
    .is_err());
    let read=args::<ReadArgs>(Endpoint::Read,r#"{"workspaceFileScopeId":"s","path":"\ud800","options":{"range":{"offset":0,"length":1}}}"#).unwrap();
    assert_eq!(read.path.0, vec![0xd800]);
    let fractional = args::<ReadArgs>(
        Endpoint::Read,
        r#"{"workspaceFileScopeId":"s","path":"file","options":{"range":{"offset":-1,"length":1.5}}}"#,
    ).unwrap();
    let range = fractional.options.0.range.unwrap();
    assert_eq!((range.offset, range.length), (Some(-1.0), Some(1.5)));
    assert!(args::<ReadArgs>(
        Endpoint::Read,
        r#"{"workspaceFileScopeId":"s","path":"file","options":{"range":{"length":null}}}"#,
    )
    .is_err());
    assert!(args::<NoArgs>(Endpoint::Generation, "[]").is_err());
    let error = Endpoint::Read.denied();
    let remote: serde_json::Value = serde_json::from_str(&error).unwrap();
    assert_eq!(remote["code"], "remote-access/denied");
    assert_eq!(remote["details"]["action"], "workspaceFiles/readBytes");
    assert_eq!(remote["details"]["reason"], "resource-invalid");
}

#[test]
fn nested_range_and_options_match_the_named_gateway_codecs() {
    for (endpoint, field, tail) in [
        (Endpoint::Text, "range", r#""range":[]"#),
        (Endpoint::Text, "range", r#""range":[1,2]"#),
        (Endpoint::Read, "options", r#""options":[]"#),
        (Endpoint::Read, "options", r#""options":{"range":[]}"#),
        (Endpoint::Read, "options", r#""options":{"range":[1,2]}"#),
        (Endpoint::Read, "options", r#""options":{"range":null}"#),
    ] {
        let input = format!(r#"{{"workspaceFileScopeId":"s","path":"p",{tail}}}"#);
        let error = match endpoint {
            Endpoint::Text => args::<TextArgs>(endpoint, &input).err(),
            _ => args::<ReadArgs>(endpoint, &input).err(),
        }
        .unwrap();
        let failure: serde_json::Value = serde_json::from_str(&error).unwrap();
        assert_eq!(failure["code"], "gateway/input-invalid");
        assert_eq!(failure["details"]["field"], field);
        assert_eq!(failure["details"]["endpoint"], endpoint.name());
        assert!(failure["message"]
            .as_str()
            .unwrap()
            .contains("failed boundary validation"));
    }
    assert!(args::<TextArgs>(
        Endpoint::Text,
        r#"{"workspaceFileScopeId":"s","path":"p","range":{}}"#
    )
    .is_ok());
    assert!(args::<ReadArgs>(
        Endpoint::Read,
        r#"{"workspaceFileScopeId":"s","path":"p","options":{"range":{}}}"#
    )
    .is_ok());
    let extra = args::<TextArgs>(
        Endpoint::Text,
        r#"{"workspaceFileScopeId":"s","path":"p","extra":true}"#,
    )
    .err()
    .unwrap();
    let failure: serde_json::Value = serde_json::from_str(&extra).unwrap();
    assert_eq!(failure["code"], "gateway/arguments-invalid");
    assert!(failure["message"]
        .as_str()
        .unwrap()
        .ends_with(r#"missing "range"; unexpected "extra""#));
}

#[test]
fn response_has_a_little_endian_json_prefix_and_an_unmodified_binary_tail() {
    let stat = WorkspaceStat {
        absolute_path: WireText(vec![0xd800]),
        version: "1".into(),
        bytes: 2,
    };
    let bytes = frame(
        &ByteMetadata {
            stat,
            offset: 0,
            eof: true,
        },
        &[255, 0],
    )
    .unwrap();
    let len = u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
    let json = std::str::from_utf8(&bytes[4..4 + len]).unwrap();
    assert!(json.contains(r#""absolutePath":"\ud800""#));
    assert!(!json.contains(r#""data""#));
    assert_eq!(&bytes[4 + len..], &[255, 0]);
    let generation = frame("kit-generation", &[]).unwrap();
    assert_eq!(&generation[4..], br#""kit-generation""#);
    assert_eq!(
        u32::from_le_bytes(generation[..4].try_into().unwrap()) as usize,
        generation.len() - 4
    );
}

#[test]
fn watch_pulls_share_one_lease_and_ordinary_calls_cannot_claim_a_stream() {
    let requests = Requests::default();
    let epoch = requests.epoch();
    assert!(requests.open_history(epoch, 27));
    let stream = requests
        .begin(epoch, Endpoint::Watch, Some(27), Some("session".into()))
        .unwrap();
    assert!(requests.start(&stream).is_err());
    let first = requests.claim(&stream, true).unwrap();
    assert!(requests.claim(&stream, true).is_err());
    assert!(requests.release_pull(&stream));
    let second = requests.claim(&stream, true).unwrap();
    assert!(Arc::ptr_eq(
        first.stream.as_ref().unwrap(),
        second.stream.as_ref().unwrap()
    ));
    requests.release_pull(&stream);
    let closing = requests.end(&stream).unwrap();
    assert!(requests.claim(&stream, true).is_err());
    assert!(Arc::ptr_eq(&closing, &requests.end(&stream).unwrap()));
    assert!(closing.close().is_ok());
    requests.finish(&stream);
    assert!(requests.end(&stream).is_none());
}

#[test]
fn closing_one_history_cancels_only_its_watch_while_reset_retires_every_watch() {
    let requests = Requests::default();
    let epoch = requests.epoch();
    for lease in [11, 22] {
        assert!(requests.open_history(epoch, lease));
    }
    let begin = |id, session: &str| {
        requests
            .begin(epoch, Endpoint::Watch, Some(id), Some(session.into()))
            .unwrap()
    };
    let one = begin(11, "one");
    let two = begin(22, "two");
    let call = requests.claim(&one, true).unwrap();
    requests.close_history(11);
    assert!(call.signal.is_cancelled());
    assert!(!requests.release_pull(&one));
    let live = requests.claim(&two, true).unwrap();
    requests.reset();
    assert!(live.signal.is_cancelled());
    assert!(!requests.release_pull(&two));
}

#[test]
fn directory_list_and_search_use_the_open_session_and_named_wire_request() {
    for name in ["workspaceFiles/list", "workspaceFiles/search"] {
        let endpoint = Endpoint::parse(name).unwrap();
        assert_eq!(endpoint.name(), name);
        let requests = Requests::default();
        let epoch = requests.epoch();
        assert!(requests.begin(epoch, endpoint, None, None).is_err());
        assert!(requests.open_history(epoch, 11));
        let id = requests
            .begin(epoch, endpoint, Some(11), Some("session".into()))
            .unwrap();
        let call = requests.start(&id).unwrap();
        requests.close_history(11);
        assert!(call.signal.is_cancelled());
    }
    assert!(args::<StatArgs>(Endpoint::List, r#"{"workspaceFileScopeId":"s","path":"."}"#).is_ok());
    let request = r#"{"workspaceFileScopeId":"s","request":{"query":"값","excludedPaths":["build"],"includeHidden":false,"respectGitignore":true}}"#;
    assert!(args::<SearchArgs>(Endpoint::Search, request).is_ok());
    for invalid in [
        r#"{"query":"missing flags"}"#,
        r#"["term", [], false, true]"#,
        "null",
    ] {
        let raw = format!(r#"{{"workspaceFileScopeId":"s","request":{invalid}}}"#);
        let failure = args::<SearchArgs>(Endpoint::Search, &raw).err().unwrap();
        let failure: serde_json::Value = serde_json::from_str(&failure).unwrap();
        assert_eq!(failure["code"], "gateway/input-invalid");
        assert_eq!(failure["details"]["field"], "request");
    }
}
