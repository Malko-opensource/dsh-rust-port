// Generated from the pinned plugin configuration declarations.
fn lookup_synced(path: &str, owner: &str) -> Option<&'static Node> {
    match (path, owner) {
        ("packages/client/shortcuts/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("stopSequenceMs".into(), Node { volatile: true, min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x41dfffffff800000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x407f400000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/client/ui-account-notifications/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("notificationPollIntervalMs".into(), Node { volatile: true, min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x41dfffffffc00000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x41224f8000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/client/ui-context-menu/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("resolutionTimeoutMs".into(), Node { volatile: true, min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x408f400000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/client/ui-settings-general/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("welcomeNoticeVersion".into(), Node { volatile: true, ..Node::new(Kind::String) })]) }) });
            Some(&RULE)
        }
        ("packages/client/ui-settings-models/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("credentialOnboarding".into(), Node { volatile: true, fallback: Some(Value::Bool(true)), ..Node::new(Kind::Boolean) })]) }) });
            Some(&RULE)
        }
        ("packages/client/ui-workspace/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("recentViewLimit".into(), Node { volatile: true, min: Some(f64::from_bits(0x0000000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4024000000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/client/locale/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("preference".into(), Node { volatile: true, pattern: Some(("/^[A-Za-z]{2,8}(?:-[A-Za-z0-9]{1,8})*$/u", regex::Regex::new("^[A-Za-z]{2,8}(?:-[A-Za-z0-9]{1,8})*$").expect("compiled settings pattern"))), ..Node::new(Kind::String) })]) }) });
            Some(&RULE)
        }
        ("packages/client/ui-chat/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("transcriptView".into(), Node { loose: true, volatile: true, ..Node::new(Kind::Union { choices: vec![Node { required: true, ..Node::new(Kind::Const { value: Value::from("compact") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("standard") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("detailed") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("verbose") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("normal") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("expanded") }) }] }) }),
("collapseTiming".into(), Node { volatile: true, fallback: Some(Value::from("completion")), ..Node::new(Kind::Union { choices: vec![Node { required: true, ..Node::new(Kind::Const { value: Value::from("completion") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("next-input") }) }] }) }),
("foldedReplies".into(), Node { volatile: true, fallback: Some(Value::from("all")), ..Node::new(Kind::Union { choices: vec![Node { required: true, ..Node::new(Kind::Const { value: Value::from("all") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("final") }) }] }) }),
("performanceUsage".into(), Node { volatile: true, fallback: Some(Value::from("detailed")), ..Node::new(Kind::Union { choices: vec![Node { required: true, ..Node::new(Kind::Const { value: Value::from("compact") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("detailed") }) }] }) }),
("linkOpening".into(), Node { volatile: true, fallback: Some(Value::from("sidebar")), ..Node::new(Kind::Union { choices: vec![Node { required: true, ..Node::new(Kind::Const { value: Value::from("sidebar") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("new-tab") }) }] }) })]) }) });
            Some(&RULE)
        }
        ("packages/client/ui-conversation/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("busyEnter".into(), Node { volatile: true, fallback: Some(Value::from("queue")), ..Node::new(Kind::Union { choices: vec![Node { required: true, ..Node::new(Kind::Const { value: Value::from("queue") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("steer") }) }] }) }),
("maxConcurrentFileUploads".into(), Node { volatile: true, min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4000000000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/client/ui-settings-account/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("contactFormUrl".into(), Node { fallback: Some(Value::from("https://trtgsjkv6r.feishu.cn/share/base/form/shrcnlCoGElW7MQznGy9r3YYXcg?hide_uid=1&hide_device_info=1&hide_harness_version=1")), pattern: Some(("/^https:\\/\\/[^/\\s]+\\//", regex::Regex::new("^https://[^/\\x{0009}-\\x{000d}\\x{0020}\\x{00a0}\\x{1680}\\x{2000}-\\x{200a}\\x{2028}\\x{2029}\\x{202f}\\x{205f}\\x{3000}\\x{feff}]+/").expect("compiled settings pattern"))), ..Node::new(Kind::String) }),
("contactSource".into(), Node { fallback: Some(Value::from("")), ..Node::new(Kind::String) }),
("version".into(), Node { volatile: true, fallback: Some(Value::from(f64::from_bits(0x3ff0000000000000))), ..Node::new(Kind::Const { value: Value::from(f64::from_bits(0x3ff0000000000000)) }) }),
("step".into(), Node { volatile: true, fallback: Some(Value::from("welcome")), ..Node::new(Kind::Union { choices: vec![Node { required: true, ..Node::new(Kind::Const { value: Value::from("welcome") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("credit") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("purpose") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("process") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("done") }) }] }) }),
("purpose".into(), Node { volatile: true, ..Node::new(Kind::Union { choices: vec![Node { required: true, ..Node::new(Kind::Const { value: Value::from("office") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("development") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("both") }) }, Node::new(Kind::Const { value: Value::Null })] }) }),
("process".into(), Node { volatile: true, ..Node::new(Kind::Union { choices: vec![Node { required: true, ..Node::new(Kind::Const { value: Value::from("compact") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("standard") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("detailed") }) }, Node::new(Kind::Const { value: Value::Null })] }) }),
("completion".into(), Node { volatile: true, ..Node::new(Kind::Union { choices: vec![Node { required: true, ..Node::new(Kind::Const { value: Value::from("completed") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("skipped") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("api-key") }) }, Node::new(Kind::Const { value: Value::Null })] }) }),
("usage".into(), Node { volatile: true, fallback: Some(Value::from("compact")), ..Node::new(Kind::Union { choices: vec![Node { required: true, ..Node::new(Kind::Const { value: Value::from("compact") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("detailed") }) }] }) }),
("developerTools".into(), Node { volatile: true, fallback: Some(Value::Bool(false)), ..Node::new(Kind::Boolean) })]) }) });
            Some(&RULE)
        }
        ("packages/client/ui-settings/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("enabled".into(), Node { volatile: true, fallback: Some(Value::Bool(true)), ..Node::new(Kind::Boolean) })]) }) });
            Some(&RULE)
        }
        ("packages/client/ui-sidebar-documentpreview/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("office".into(), Node { volatile: true, fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("maxCachedEntries".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x433fffffffffffff)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4020000000000000))), ..Node::new(Kind::Number) }),
("maxCachedBytes".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x433fffffffffffff)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4190000000000000))), ..Node::new(Kind::Number) }),
("maxPending".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x433fffffffffffff)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4020000000000000))), ..Node::new(Kind::Number) }),
("maxReaders".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x433fffffffffffff)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4040000000000000))), ..Node::new(Kind::Number) })]) }) }),
("excel".into(), Node { volatile: true, fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("maxBytes".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x433fffffffffffff)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4170000000000000))), ..Node::new(Kind::Number) }),
("maxCells".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x433fffffffffffff)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x410e848000000000))), ..Node::new(Kind::Number) }),
("timeoutMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x41dfffffffc00000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40cd4c0000000000))), ..Node::new(Kind::Number) })]) }) })]) }) });
            Some(&RULE)
        }
        ("packages/client/connection/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("recovery".into(), Node { volatile: true, fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("backoffBaseMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x41dfffffffc00000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x407f400000000000))), ..Node::new(Kind::Number) }),
("backoffFactor".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x7fefffffffffffff)), fallback: Some(Value::from(f64::from_bits(0x4000000000000000))), ..Node::new(Kind::Number) }),
("backoffMaxMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x41dfffffffc00000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40c3880000000000))), ..Node::new(Kind::Number) }),
("generationReadyWarnMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x41dfffffffc00000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40a7700000000000))), ..Node::new(Kind::Number) }),
("generationReadyTimeoutMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x41dfffffffc00000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40cd4c0000000000))), ..Node::new(Kind::Number) })]) }) }),
("trustedHosts".into(), Node { fallback: Some(Value::Array(vec![])), ..Node::new(Kind::Array { inner: Box::new(Node { required: true, ..Node::new(Kind::String) }) }) }),
("maxRequestBodyBytes".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x41b2c00000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/client/ui-theme/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("preference".into(), Node { volatile: true, fallback: Some(Value::from("system")), ..Node::new(Kind::Union { choices: vec![Node { required: true, ..Node::new(Kind::Const { value: Value::from("light") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("dark") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("system") }) }] }) }),
("fontSize".into(), Node { volatile: true, min: Some(f64::from_bits(0x4024000000000000)), max: Some(f64::from_bits(0x4036000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x402c000000000000))), ..Node::new(Kind::Number) }),
("codeFontSize".into(), Node { volatile: true, min: Some(f64::from_bits(0x4024000000000000)), max: Some(f64::from_bits(0x4030000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4026000000000000))), ..Node::new(Kind::Number) }),
("terminalFontSize".into(), Node { volatile: true, min: Some(f64::from_bits(0x4024000000000000)), max: Some(f64::from_bits(0x4034000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x402a000000000000))), ..Node::new(Kind::Number) }),
("textFontFamily".into(), Node { volatile: true, fallback: Some(Value::from("")), ..Node::new(Kind::String) }),
("codeFontFamily".into(), Node { volatile: true, fallback: Some(Value::from("")), ..Node::new(Kind::String) }),
("terminalFontFamily".into(), Node { volatile: true, fallback: Some(Value::from("")), ..Node::new(Kind::String) })]) }) });
            Some(&RULE)
        }
        _ => None,
    }
}
