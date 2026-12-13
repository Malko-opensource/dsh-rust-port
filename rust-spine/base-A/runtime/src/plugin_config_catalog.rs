// Generated from the pinned plugin configuration declarations.
fn lookup(path: &str, owner: &str) -> Option<&'static Node> {
    match (path, owner) {
        ("packages/acp/acp/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("provider".into(), Node::new(Kind::String)),
("model".into(), Node::new(Kind::String)),
("sessionListPageSize".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4059000000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/api/job-controller/src/index.ts", "JobController.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("observeFlushMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4059000000000000))), ..Node::new(Kind::Number) }),
("observeMaxFrameBytes".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40f0000000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/api/session-controller/src/index.ts", "SessionController.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("nativeOpen".into(), Node::new(Kind::Boolean)),
("listWorkSliceMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4030000000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/api/workspace-controller/src/index.ts", "WorkspaceController.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("documentsDirectory".into(), Node::new(Kind::String)),
("documentsLookupTimeoutMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40c3880000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/api/workspace-files/src/index.ts", "WorkspaceFiles.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("maxBytes".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4140000000000000))), ..Node::new(Kind::Number) }),
("maxFileBytes".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x433ffffffffffffe)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4180000000000000))), ..Node::new(Kind::Number) }),
("maxLines".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40b3880000000000))), ..Node::new(Kind::Number) }),
("maxEntries".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x409f400000000000))), ..Node::new(Kind::Number) }),
("search".into(), Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("maxResults".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4080000000000000))), ..Node::new(Kind::Number) }),
("maxEntries".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40f86a0000000000))), ..Node::new(Kind::Number) }),
("graceMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x41dfffffffc00000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40a7700000000000))), ..Node::new(Kind::Number) }),
("timeoutMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x41dfffffffc00000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40dd4c0000000000))), ..Node::new(Kind::Number) }),
("stderrMaxBytes".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40f0000000000000))), ..Node::new(Kind::Number) })]) }) })]) }) });
            Some(&RULE)
        }
        ("packages/attachment/attachment-local/src/index.ts", "LocalAttachmentStore.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("dshHome".into(), Node::new(Kind::String)),
("maxImageBytes".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4189000000000000))), ..Node::new(Kind::Number) }),
("maxImagesPerMessage".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4034000000000000))), ..Node::new(Kind::Number) }),
("maxMessageImageBytes".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x41a9000000000000))), ..Node::new(Kind::Number) }),
("maxImagePixels".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x418e848000000000))), ..Node::new(Kind::Number) }),
("maxImageDimension".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40efffe000000000))), ..Node::new(Kind::Number) }),
("normalizedImageMaxPixels".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4150000000000000))), ..Node::new(Kind::Number) }),
("normalizedImageMaxDimension".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40c0000000000000))), ..Node::new(Kind::Number) }),
("normalizedImageMaxBytes".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4150000000000000))), ..Node::new(Kind::Number) }),
("requestImageMinShrinkFactor".into(), Node { min: Some(f64::from_bits(0x3ff0000000000001)), max: Some(f64::from_bits(0x7fefffffffffffff)), fallback: Some(Value::from(f64::from_bits(0x3ff199999999999a))), ..Node::new(Kind::Number) }),
("requestImageByteHeadroom".into(), Node { min: Some(f64::from_bits(0x0000000000000001)), max: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x3fee666666666666))), ..Node::new(Kind::Number) }),
("imageCompressionConcurrency".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x4020000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4000000000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/bundle/sdk-app/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("profile".into(), Node { fallback: Some(Value::from("sdk")), ..Node::new(Kind::String) })]) }) });
            Some(&RULE)
        }
        ("packages/client/connection/src/recovery-config.ts", "ConnectionRecoveryConfigSchema") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("backoffBaseMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x41dfffffffc00000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x407f400000000000))), ..Node::new(Kind::Number) }),
("backoffFactor".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x7fefffffffffffff)), fallback: Some(Value::from(f64::from_bits(0x4000000000000000))), ..Node::new(Kind::Number) }),
("backoffMaxMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x41dfffffffc00000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40c3880000000000))), ..Node::new(Kind::Number) }),
("generationReadyWarnMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x41dfffffffc00000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40a7700000000000))), ..Node::new(Kind::Number) }),
("generationReadyTimeoutMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x41dfffffffc00000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40cd4c0000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/client/hmr/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("pollIntervalMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x407f400000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/client/remote-connection/src/index.ts", "RemoteConnection.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("cookieMaxAgeDays".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x403e000000000000))), ..Node::new(Kind::Number) }),
("ticketLifetimeMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x41dfffffffc00000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40fd4c0000000000))), ..Node::new(Kind::Number) }),
("pollIntervalMs".into(), Node { min: Some(f64::from_bits(0x4059000000000000)), max: Some(f64::from_bits(0x41dfffffffc00000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x408f400000000000))), ..Node::new(Kind::Number) }),
("pairing".into(), Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("requestTtlMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x41dfffffffc00000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x41124f8000000000))), ..Node::new(Kind::Number) }),
("maxRequests".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4040000000000000))), ..Node::new(Kind::Number) }),
("requestIntervalMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x408f400000000000))), ..Node::new(Kind::Number) }),
("pollIntervalMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x41dfffffffc00000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x409f400000000000))), ..Node::new(Kind::Number) }),
("requestTimeoutMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x41dfffffffc00000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40c3880000000000))), ..Node::new(Kind::Number) }),
("maxRetries".into(), Node { min: Some(f64::from_bits(0x0000000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4008000000000000))), ..Node::new(Kind::Number) }),
("retryMaxDelayMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x41dfffffffc00000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40c3880000000000))), ..Node::new(Kind::Number) })]) }) })]) }) });
            Some(&RULE)
        }
        ("packages/client/ui-trajectory/src/index.ts", "SessionToolResults.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("maxResultsPerSession".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x408f400000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/connector/feishu/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("binDir".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), ..Node::new(Kind::String) })]) }) });
            Some(&RULE)
        }
        ("packages/connector/linear/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("url".into(), Node { fallback: Some(Value::from("https://mcp.linear.app/mcp")), ..Node::new(Kind::String) }),
("toolLoading".into(), Node { fallback: Some(Value::from("on-demand")), ..Node::new(Kind::Union { choices: vec![Node { required: true, ..Node::new(Kind::Const { value: Value::from("eager") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("on-demand") }) }] }) })]) }) });
            Some(&RULE)
        }
        ("packages/connector/notion/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("url".into(), Node { fallback: Some(Value::from("https://mcp.notion.com/mcp")), ..Node::new(Kind::String) }),
("toolLoading".into(), Node { fallback: Some(Value::from("on-demand")), ..Node::new(Kind::Union { choices: vec![Node { required: true, ..Node::new(Kind::Const { value: Value::from("eager") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("on-demand") }) }] }) })]) }) });
            Some(&RULE)
        }
        ("packages/connector/tencent-docs/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("url".into(), Node { fallback: Some(Value::from("https://docs.qq.com/openapi/mcp")), ..Node::new(Kind::String) }),
("toolLoading".into(), Node { fallback: Some(Value::from("on-demand")), ..Node::new(Kind::Union { choices: vec![Node { required: true, ..Node::new(Kind::Const { value: Value::from("eager") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("on-demand") }) }] }) })]) }) });
            Some(&RULE)
        }
        ("packages/connector/tencent-meeting/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("binDir".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), ..Node::new(Kind::String) }),
("skillsDir".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), ..Node::new(Kind::String) })]) }) });
            Some(&RULE)
        }
        ("packages/connector/wecom/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("binDir".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), ..Node::new(Kind::String) }),
("skillsDir".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), ..Node::new(Kind::String) })]) }) });
            Some(&RULE)
        }
        ("packages/context/time-context/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("timeZone".into(), Node::new(Kind::String)),
("refreshIntervalMs".into(), Node::new(Kind::Number))]) }) });
            Some(&RULE)
        }
        ("packages/context/tmux-context/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("refreshIntervalMs".into(), Node::new(Kind::Number))]) }) });
            Some(&RULE)
        }
        ("packages/core/agent-tool-presentation/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("mode".into(), Node { required: true, ..Node::new(Kind::Union { choices: vec![Node { required: true, ..Node::new(Kind::Const { value: Value::from("native") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("ptc") }) }] }) })]) }) });
            Some(&RULE)
        }
        ("packages/core/tool-registry-ptc/src/config.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("maxSubCallsPerMinute".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4090000000000000))), ..Node::new(Kind::Number) }),
("maxParallelSubCalls".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4024000000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/core/tools/src/index.ts", "ToolsService.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("mode".into(), Node::new(Kind::Never)),
("maxParallelSubCalls".into(), Node::new(Kind::Never))]) }) });
            Some(&RULE)
        }
        ("packages/credentials/credentials-local/src/index.ts", "LocalCredentialProvider.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("path".into(), Node::new(Kind::String)),
("dshHome".into(), Node::new(Kind::String)),
("watch".into(), Node { fallback: Some(Value::Bool(true)), ..Node::new(Kind::Boolean) }),
("debounceMs".into(), Node { min: Some(f64::from_bits(0x0000000000000000)), fallback: Some(Value::from(f64::from_bits(0x4059000000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/deliverables/tool-present/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("maxFiles".into(), Node { fallback: Some(Value::from(f64::from_bits(0x4020000000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/deliverables/workspace-changes/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("timeoutMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x40a7700000000000))), ..Node::new(Kind::Number) }),
("outputMaxBytes".into(), Node { fallback: Some(Value::from(f64::from_bits(0x4160000000000000))), ..Node::new(Kind::Number) }),
("maxFiles".into(), Node { fallback: Some(Value::from(f64::from_bits(0x407f400000000000))), ..Node::new(Kind::Number) }),
("maxFileBytes".into(), Node { fallback: Some(Value::from(f64::from_bits(0x4140000000000000))), ..Node::new(Kind::Number) }),
("diffTimeoutMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x4059000000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/experimental/api-speech-to-text/src/index.ts", "SpeechController.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("maxAudioBytes".into(), Node { min: Some(f64::from_bits(0x4047000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4150000000000000))), ..Node::new(Kind::Number) }),
("maxDurationSeconds".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x405e000000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/experimental/claude-code-mods/src/index.ts", "ClaudeCodeMods.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("hookTimeoutMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x40c3880000000000))), ..Node::new(Kind::Number) }),
("catchTimeoutMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x408f400000000000))), ..Node::new(Kind::Number) }),
("processTimeoutMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x40dd4c0000000000))), ..Node::new(Kind::Number) }),
("toolAliases".into(), Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Dict { inner: Box::new(Node::new(Kind::String)) }) }),
("bandColumns".into(), Node { fallback: Some(Value::from(f64::from_bits(0x405e000000000000))), ..Node::new(Kind::Number) }),
("bandRows".into(), Node { fallback: Some(Value::from(f64::from_bits(0x4024000000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/experimental/client-ui-forge/src/index.ts", "ForgePanelController.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("gitCommand".into(), Node { fallback: Some(Value::from("git")), ..Node::new(Kind::String) }),
("gitTimeoutMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x40c3880000000000))), ..Node::new(Kind::Number) }),
("graceMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x408f400000000000))), ..Node::new(Kind::Number) }),
("maxOutputBytes".into(), Node { fallback: Some(Value::from(f64::from_bits(0x4130000000000000))), ..Node::new(Kind::Number) }),
("readinessTimeoutMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x40cd4c0000000000))), ..Node::new(Kind::Number) }),
("maxBranches".into(), Node { fallback: Some(Value::from(f64::from_bits(0x4049000000000000))), ..Node::new(Kind::Number) }),
("worktreePrefix".into(), Node { fallback: Some(Value::from("dsh-")), ..Node::new(Kind::String) }),
("maxDiffBytes".into(), Node { fallback: Some(Value::from(f64::from_bits(0x4160000000000000))), ..Node::new(Kind::Number) }),
("maxUntrackedFiles".into(), Node { fallback: Some(Value::from(f64::from_bits(0x4059000000000000))), ..Node::new(Kind::Number) }),
("maxCachedDiffBytes".into(), Node { fallback: Some(Value::from(f64::from_bits(0x4170000000000000))), ..Node::new(Kind::Number) }),
("maxCommits".into(), Node { fallback: Some(Value::from(f64::from_bits(0x406f400000000000))), ..Node::new(Kind::Number) }),
("testPaths".into(), Node { fallback: Some(Value::Array(vec![])), ..Node::new(Kind::Array { inner: Box::new(Node::new(Kind::String)) }) }),
("interfacePaths".into(), Node { fallback: Some(Value::Array(vec![])), ..Node::new(Kind::Array { inner: Box::new(Node::new(Kind::String)) }) }),
("maxCachedReviewBytes".into(), Node { fallback: Some(Value::from(f64::from_bits(0x4170000000000000))), ..Node::new(Kind::Number) }),
("reviewRefreshMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x40ed4c0000000000))), ..Node::new(Kind::Number) }),
("statusMaxAgeMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x40c3880000000000))), ..Node::new(Kind::Number) }),
("lensTimeoutMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x40ed4c0000000000))), ..Node::new(Kind::Number) }),
("maxLensReadBytes".into(), Node { fallback: Some(Value::from(f64::from_bits(0x4180000000000000))), ..Node::new(Kind::Number) }),
("maxCachedLensBytes".into(), Node { fallback: Some(Value::from(f64::from_bits(0x4150000000000000))), ..Node::new(Kind::Number) }),
("maxAnnotationsPerFile".into(), Node { fallback: Some(Value::from(f64::from_bits(0x4059000000000000))), ..Node::new(Kind::Number) }),
("reviewListIntervalMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x40fd4c0000000000))), ..Node::new(Kind::Number) }),
("reviewCountIntervalMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x41124f8000000000))), ..Node::new(Kind::Number) }),
("reviewMaxBackoffMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x413b774000000000))), ..Node::new(Kind::Number) }),
("reviewPageSize".into(), Node { fallback: Some(Value::from(f64::from_bits(0x4049000000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/experimental/computer-use-cua-driver-native/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::new() }) });
            Some(&RULE)
        }
        ("packages/experimental/cua-mcp/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("consent".into(), Node { fallback: Some(Value::from("elicit")), ..Node::new(Kind::Union { choices: vec![Node::new(Kind::Const { value: Value::from("allow") }), Node::new(Kind::Const { value: Value::from("elicit") })] }) }),
("workspace".into(), Node { required: true, ..Node::new(Kind::String) })]) }) });
            Some(&RULE)
        }
        ("packages/experimental/deepseek-chat-import/src/index.ts", "DeepseekChatImportService.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("maxSessions".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x408f400000000000))), ..Node::new(Kind::Number) }),
("maxUploadBytes".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x41c0000000000000))), ..Node::new(Kind::Number) }),
("maxEntryBytes".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x41b0000000000000))), ..Node::new(Kind::Number) }),
("maxTitleBytes".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4054000000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/experimental/forge-session/src/index.ts", "ForgeSessionService.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("discoveryTimeoutMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x40dd4c0000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/experimental/forge/src/index.ts", "ForgeService.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("activeIntervalMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x40cd4c0000000000))), ..Node::new(Kind::Number) }),
("idleIntervalMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x40ed4c0000000000))), ..Node::new(Kind::Number) }),
("maxBackoffMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x41224f8000000000))), ..Node::new(Kind::Number) }),
("fetchTimeoutMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x40dd4c0000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/experimental/frame-forwarding/src/config.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("maxFrames".into(), Node { min: Some(f64::from_bits(0x4008000000000000)), max: Some(f64::from_bits(0x4030000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4008000000000000))), ..Node::new(Kind::Number) }),
("maxBytes".into(), Node { fallback: Some(Value::from("auto")), ..Node::new(Kind::Union { choices: vec![Node::new(Kind::Const { value: Value::from("auto") }), Node { min: Some(f64::from_bits(0x40b0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), ..Node::new(Kind::Number) }] }) }),
("requestTimeoutMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x41dfffffff800000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40c3880000000000))), ..Node::new(Kind::Number) }),
("maxPendingRequests".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x40f0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4060000000000000))), ..Node::new(Kind::Number) }),
("maxQueuedEvents".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x40b0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4070000000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/experimental/im-session-commands/src/config.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("allow".into(), Node { fallback: Some(Value::from("all")), ..Node::new(Kind::Union { choices: vec![Node { required: true, ..Node::new(Kind::Const { value: Value::from("all") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("admins") }) }] }) }),
("admins".into(), Node { fallback: Some(Value::Array(vec![])), ..Node::new(Kind::Array { inner: Box::new(Node::new(Kind::String)) }) }),
("passthrough".into(), Node { fallback: Some(Value::Array(vec![Value::from("compact")])), ..Node::new(Kind::Array { inner: Box::new(Node::new(Kind::String)) }) }),
("resettable".into(), Node { fallback: Some(Value::Array(vec![Value::from("dispatcher")])), ..Node::new(Kind::Array { inner: Box::new(Node::new(Kind::String)) }) }),
("locale".into(), Node { fallback: Some(Value::from("zh")), ..Node::new(Kind::Union { choices: vec![Node { required: true, ..Node::new(Kind::Const { value: Value::from("zh") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("en") }) }] }) }),
("retentionMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x41c2064200000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/experimental/llm-mock/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("reply".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from("This is a mock model reply.")), ..Node::new(Kind::String) })]) }) });
            Some(&RULE)
        }
        ("packages/experimental/read-aloud/src/index.ts", "ReadAloudController.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("segmentSeconds".into(), Node { min: Some(f64::from_bits(0x4014000000000000)), max: Some(f64::from_bits(0x4072c00000000000)), fallback: Some(Value::from(f64::from_bits(0x403e000000000000))), ..Node::new(Kind::Number) }),
("dispatchBelowSeconds".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x4072c00000000000)), fallback: Some(Value::from(f64::from_bits(0x402e000000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/experimental/terminal-panel/src/config.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("backendType".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from("shell")), ..Node::new(Kind::String) }),
("cols".into(), Node { min: Some(f64::from_bits(0x4000000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4064000000000000))), ..Node::new(Kind::Number) }),
("rows".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4044000000000000))), ..Node::new(Kind::Number) }),
("preferredShells".into(), Node { fallback: Some(Value::Array(vec![])), ..Node::new(Kind::Array { inner: Box::new(Node { min: Some(f64::from_bits(0x3ff0000000000000)), ..Node::new(Kind::String) }) }) }),
("environment".into(), Node { fallback: Some(Value::Object(Map::from_iter([("PAGER".into(), Value::from("cat")), ("GIT_PAGER".into(), Value::from("cat"))]))), ..Node::new(Kind::Dict { inner: Box::new(Node::new(Kind::String)) }) }),
("startupSilenceMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x41dfffffffc00000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4072c00000000000))), ..Node::new(Kind::Number) }),
("startupTimeoutMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x41dfffffffc00000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40cd4c0000000000))), ..Node::new(Kind::Number) }),
("promptSilenceMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x41dfffffffc00000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4072c00000000000))), ..Node::new(Kind::Number) }),
("probeIntervalMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x41dfffffffc00000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x408f400000000000))), ..Node::new(Kind::Number) }),
("idleSilenceMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x41dfffffffc00000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40a7700000000000))), ..Node::new(Kind::Number) }),
("timeoutMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x41dfffffffc00000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40dd4c0000000000))), ..Node::new(Kind::Number) }),
("maxReadBytes".into(), Node { min: Some(f64::from_bits(0x4050000000000000)), max: Some(f64::from_bits(0x433fffffffffffff)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4110000000000000))), ..Node::new(Kind::Number) }),
("readUserTerminals".into(), Node { fallback: Some(Value::Bool(true)), ..Node::new(Kind::Boolean) })]) }) });
            Some(&RULE)
        }
        ("packages/experimental/tool-ralph/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("subagentProvider".into(), Node { fallback: Some(Value::from("spawn")), ..Node::new(Kind::String) }),
("maxRounds".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x433fffffffffffff)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4070000000000000))), ..Node::new(Kind::Number) }),
("maxHandoffChars".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x433fffffffffffff)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40d0000000000000))), ..Node::new(Kind::Number) }),
("maxResultChars".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x433fffffffffffff)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40d0000000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/experimental/tool-subagent-oar/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("providers".into(), Node { required: true, fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Dict { inner: Box::new(Node { min: Some(f64::from_bits(0x3ff0000000000000)), ..Node::new(Kind::String) }) }) }),
("toolName".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from("subagent_oar")), ..Node::new(Kind::String) })]) }) });
            Some(&RULE)
        }
        ("packages/experimental/tool-terminal/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("enableRunInBackground".into(), Node { fallback: Some(Value::Bool(true)), ..Node::new(Kind::Boolean) }),
("maxResultBytes".into(), Node { min: Some(f64::from_bits(0x4050000000000000)), max: Some(f64::from_bits(0x433fffffffffffff)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4110000000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/experimental/webhook-github/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("source".into(), Node { required: true, ..Node::new(Kind::String) }),
("path".into(), Node { required: true, ..Node::new(Kind::String) }),
("secretEnv".into(), Node { required: true, ..Node::new(Kind::String) }),
("maxBodyBytes".into(), Node { required: true, min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x433fffffffffffff)), step: Some(f64::from_bits(0x3ff0000000000000)), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/extensions/cordis-host-runner/src/index.ts", "DynamicCordisRunnerService.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("vmTimeoutMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40b3880000000000))), ..Node::new(Kind::Number) }),
("clientInspectTimeoutMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x41dfffffffc00000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40c3880000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/feedback/message-feedback/src/index.ts", "MessageFeedbackService.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("maxNoteBytes".into(), Node { required: true, min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/goal/goal/src/index.ts", "GoalService.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("defaultMaxGoalRounds".into(), Node { fallback: Some(Value::from(f64::from_bits(0x4070000000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/goal/tool-goal/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("blockedAfterConsecutiveRounds".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4008000000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/guard/repeat-tool-reminder/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("thresholds".into(), Node { fallback: Some(Value::Array(vec![Value::from(f64::from_bits(0x4008000000000000)), Value::from(f64::from_bits(0x4014000000000000)), Value::from(f64::from_bits(0x4020000000000000))])), ..Node::new(Kind::Array { inner: Box::new(Node::new(Kind::Number)) }) }),
("include".into(), Node { fallback: Some(Value::Array(vec![])), ..Node::new(Kind::Array { inner: Box::new(Node::new(Kind::String)) }) }),
("exclude".into(), Node { fallback: Some(Value::Array(vec![])), ..Node::new(Kind::Array { inner: Box::new(Node::new(Kind::String)) }) }),
("restartCountAfter".into(), Node { fallback: Some(Value::Array(vec![])), ..Node::new(Kind::Array { inner: Box::new(Node::new(Kind::String)) }) }),
("argumentsPreviewChars".into(), Node { fallback: Some(Value::from(f64::from_bits(0x407f400000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/host/authentication-token/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("cookieMaxAgeDays".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x403e000000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/host/directory-picker-browse/src/index.ts", "BrowseDirectoryPicker.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("maxEntries".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x408f400000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/host/frontend-static/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("distIndex".into(), Node { required: true, ..Node::new(Kind::String) })]) }) });
            Some(&RULE)
        }
        ("packages/interaction/tool-ask-user/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("mode".into(), Node { fallback: Some(Value::from("legacy")), ..Node::new(Kind::Union { choices: vec![Node { required: true, ..Node::new(Kind::Const { value: Value::from("legacy") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("timed") }) }] }) }),
("timeout".into(), Node { fallback: Some(Value::from(f64::from_bits(0x405e000000000000))), ..Node::new(Kind::Union { choices: vec![Node { required: true, ..Node::new(Kind::Const { value: Value::from(f64::from_bits(0xbff0000000000000)) }) }, Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x4140624d80000000)), step: Some(f64::from_bits(0x3ff0000000000000)), ..Node::new(Kind::Number) }] }) })]) }) });
            Some(&RULE)
        }
        ("packages/interaction/user-approval/src/index.ts", "ApprovalService.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("policy".into(), Node { fallback: Some(Value::from("ask")), ..Node::new(Kind::Union { choices: vec![Node { required: true, ..Node::new(Kind::Const { value: Value::from("ask") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("never") }) }] }) })]) }) });
            Some(&RULE)
        }
        ("packages/interaction/user-questions/src/index.ts", "UserQuestionService.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::new() }) });
            Some(&RULE)
        }
        ("packages/jobs/jobs-local/src/index.ts", "LocalJobRegistry.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("maxConcurrentJobsPerOwner".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x433fffffffffffff)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4024000000000000))), ..Node::new(Kind::Number) }),
("retainBytes".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x433fffffffffffff)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4110000000000000))), ..Node::new(Kind::Number) }),
("settledRetainBytes".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x433fffffffffffff)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40d0000000000000))), ..Node::new(Kind::Number) }),
("pumpPollMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), max: Some(f64::from_bits(0x433fffffffffffff)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4062c00000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/jobs/tool-jobs/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("waitTimeoutMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40dd4c0000000000))), ..Node::new(Kind::Number) }),
("maxWaitTimeoutMs".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x41224f8000000000))), ..Node::new(Kind::Number) }),
("completionDelivery".into(), Node { fallback: Some(Value::from("wakeup")), ..Node::new(Kind::Union { choices: vec![Node { required: true, ..Node::new(Kind::Const { value: Value::from("quiet") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("wakeup") }) }] }) }),
("maxConsecutiveWakes".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), ..Node::new(Kind::Number) }),
("inlineOutputBytes".into(), Node { min: Some(f64::from_bits(0x0000000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40a0000000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/llm/llm-retry/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::new() }) });
            Some(&RULE)
        }
        ("packages/llm/plugin-package-inventory-deepseek/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("enabled".into(), Node { fallback: Some(Value::Bool(true)), ..Node::new(Kind::Boolean) })]) }) });
            Some(&RULE)
        }
        ("packages/llm/token-meter/src/index.ts", "TokenMeter.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::new() }) });
            Some(&RULE)
        }
        ("packages/preset/agent-preset/src/index.ts", "AgentPreset.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("id".into(), Node { required: true, ..Node::new(Kind::String) }),
("name".into(), Node::new(Kind::String)),
("description".into(), Node::new(Kind::String)),
("order".into(), Node::new(Kind::Number)),
("plugins".into(), Node { required: true, fallback: Some(Value::Array(vec![])), ..Node::new(Kind::Array { inner: Box::new(Node::new(Kind::Any)) }) })]) }) });
            Some(&RULE)
        }
        ("packages/preset/persona/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("prefix".into(), Node { required: true, ..Node::new(Kind::String) }),
("suffix".into(), Node { fallback: Some(Value::from("")), ..Node::new(Kind::String) }),
("complete".into(), Node { fallback: Some(Value::Bool(false)), ..Node::new(Kind::Boolean) }),
("includeRuntimeContext".into(), Node { fallback: Some(Value::Bool(true)), ..Node::new(Kind::Boolean) })]) }) });
            Some(&RULE)
        }
        ("packages/sandbox/sandbox-local/src/index.ts", "LocalSandboxProvider.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("runnerCommand".into(), Node { fallback: Some(Value::Array(vec![])), ..Node::new(Kind::Array { inner: Box::new(Node::new(Kind::String)) }) }),
("runnerFailureSignatures".into(), Node { fallback: Some(Value::Array(vec![])), ..Node::new(Kind::Array { inner: Box::new(Node::new(Kind::String)) }) }),
("probeTimeoutMs".into(), Node { min: Some(f64::from_bits(0x0000000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40b3880000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/sandbox/sandbox-policy/src/index.ts", "SandboxPolicyService.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("mode".into(), Node { fallback: Some(Value::from("read-only")), ..Node::new(Kind::Union { choices: vec![Node { required: true, ..Node::new(Kind::Const { value: Value::from("read-only") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("workspace-write") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("danger-full-access") }) }] }) }),
("workspaceRoot".into(), Node::new(Kind::String)),
("additionalWritableRoots".into(), Node { fallback: Some(Value::Array(vec![])), ..Node::new(Kind::Array { inner: Box::new(Node::new(Kind::String)) }) })]) }) });
            Some(&RULE)
        }
        ("packages/session/session-persistence-jsonl/src/index.ts", "JsonlCompressionSchema") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::from("zstd")), ..Node::new(Kind::Union { choices: vec![Node::new(Kind::Const { value: Value::from("zstd") }), Node::new(Kind::Const { value: Value::from("none") })] }) });
            Some(&RULE)
        }
        ("packages/session/session-persistence-jsonl/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("root".into(), Node { required: true, ..Node::new(Kind::String) }),
("compression".into(), Node { fallback: Some(Value::from("zstd")), ..Node::new(Kind::Union { choices: vec![Node::new(Kind::Const { value: Value::from("zstd") }), Node::new(Kind::Const { value: Value::from("none") })] }) }),
("listConcurrency".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4008000000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/session/session-persistence-sqlite/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("root".into(), Node { required: true, ..Node::new(Kind::String) }),
("compression".into(), Node { fallback: Some(Value::from("zstd")), ..Node::new(Kind::Union { choices: vec![Node::new(Kind::Const { value: Value::from("zstd") }), Node::new(Kind::Const { value: Value::from("none") })] }) }),
("listConcurrency".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4008000000000000))), ..Node::new(Kind::Number) }),
("recovery".into(), Node { fallback: Some(Value::from("replace")), ..Node::new(Kind::Union { choices: vec![Node::new(Kind::Const { value: Value::from("replace") }), Node::new(Kind::Const { value: Value::from("report") })] }) }),
("coldAfterDays".into(), Node { min: Some(f64::from_bits(0x0000000000000000)), max: Some(f64::from_bits(0x40e1d28000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x403e000000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/session/session-projection-cache/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("writeEveryEvents".into(), Node { required: true, min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), ..Node::new(Kind::Number) }),
("writeIntervalMs".into(), Node { required: true, min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/session/session-title/src/index.ts", "SessionTitleService.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("fallbackMaxWords".into(), Node { required: true, min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), ..Node::new(Kind::Number) }),
("fallbackMaxBytes".into(), Node { required: true, min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), ..Node::new(Kind::Number) }),
("maxTitleBytes".into(), Node { required: true, min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/session/working-directory/src/index.ts", "WorkingDirectoryService.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("defaultDirectory".into(), Node::new(Kind::String))]) }) });
            Some(&RULE)
        }
        ("packages/shell/shell-env/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("dshHome".into(), Node::new(Kind::String))]) }) });
            Some(&RULE)
        }
        ("packages/shell/tool-bash-persistent/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("backendType".into(), Node { fallback: Some(Value::from("shell")), ..Node::new(Kind::String) }),
("timeoutMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x41124f8000000000))), ..Node::new(Kind::Number) }),
("maxOutputChars".into(), Node { fallback: Some(Value::from(f64::from_bits(0x40cf400000000000))), ..Node::new(Kind::Number) }),
("description".into(), Node { fallback: Some(Value::from("Run commands in a persistent bash shell. State, including the current directory and exported environment variables, persists across calls for this agent.")), ..Node::new(Kind::String) })]) }) });
            Some(&RULE)
        }
        ("packages/shell/tool-bash/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("enableRunInBackground".into(), Node { fallback: Some(Value::Bool(true)), ..Node::new(Kind::Boolean) }),
("promoteOnTimeout".into(), Node { fallback: Some(Value::Bool(true)), ..Node::new(Kind::Boolean) })]) }) });
            Some(&RULE)
        }
        ("packages/shell/tool-pwsh-persistent/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("backendType".into(), Node { fallback: Some(Value::from("shell")), ..Node::new(Kind::String) }),
("timeoutMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x41124f8000000000))), ..Node::new(Kind::Number) }),
("maxOutputChars".into(), Node { fallback: Some(Value::from(f64::from_bits(0x40cf400000000000))), ..Node::new(Kind::Number) }),
("description".into(), Node { fallback: Some(Value::from("Run commands in a persistent PowerShell shell. State, including the current directory and exported environment variables, persists across calls for this agent.")), ..Node::new(Kind::String) })]) }) });
            Some(&RULE)
        }
        ("packages/shell/tool-pwsh/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("enableRunInBackground".into(), Node { fallback: Some(Value::Bool(true)), ..Node::new(Kind::Boolean) }),
("promoteOnTimeout".into(), Node { fallback: Some(Value::Bool(true)), ..Node::new(Kind::Boolean) })]) }) });
            Some(&RULE)
        }
        ("packages/skill/skill-filesystem/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("providerName".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from("filesystem")), ..Node::new(Kind::String) }),
("includeDefaultRoots".into(), Node { fallback: Some(Value::Bool(true)), ..Node::new(Kind::Boolean) }),
("dshHome".into(), Node::new(Kind::String)),
("agentsHome".into(), Node::new(Kind::String)),
("customSkillDirs".into(), Node { fallback: Some(Value::Array(vec![])), ..Node::new(Kind::Array { inner: Box::new(Node::new(Kind::String)) }) }),
("watch".into(), Node { fallback: Some(Value::Bool(true)), ..Node::new(Kind::Boolean) }),
("watchUsePolling".into(), Node { fallback: Some(Value::Bool(false)), ..Node::new(Kind::Boolean) }),
("watchStabilityThresholdMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x4069000000000000))), ..Node::new(Kind::Number) }),
("watchPollIntervalMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x4059000000000000))), ..Node::new(Kind::Number) }),
("watchMaxProjects".into(), Node { fallback: Some(Value::from(f64::from_bits(0x4060000000000000))), ..Node::new(Kind::Number) }),
("watchFollowSymlinks".into(), Node { fallback: Some(Value::Bool(true)), ..Node::new(Kind::Boolean) }),
("bundledSkillDir".into(), Node::new(Kind::String))]) }) });
            Some(&RULE)
        }
        ("packages/skill/skill-office/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("assetRoot".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), ..Node::new(Kind::String) }),
("pythonEnvironment".into(), Node { fallback: Some(Value::from("workspace-dependencies")), ..Node::new(Kind::Union { choices: vec![Node::new(Kind::Const { value: Value::from("workspace-dependencies") }), Node::new(Kind::Const { value: Value::from("user") })] }) })]) }) });
            Some(&RULE)
        }
        ("packages/skill/skill/src/index.ts", "SkillRegistry.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("collectCacheMaxEntries".into(), Node { fallback: Some(Value::from(f64::from_bits(0x4060000000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/skill/tool-skill/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("catalogDescriptionMaxLength".into(), Node { fallback: Some(Value::from(f64::from_bits(0x407f400000000000))), ..Node::new(Kind::Number) }),
("excludedSkills".into(), Node { fallback: Some(Value::Array(vec![])), ..Node::new(Kind::Array { inner: Box::new(Node::new(Kind::String)) }) })]) }) });
            Some(&RULE)
        }
        ("packages/skill/tool-workspace-dependencies/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("source".into(), Node { required: true, min: Some(f64::from_bits(0x3ff0000000000000)), ..Node::new(Kind::String) }),
("root".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), ..Node::new(Kind::String) })]) }) });
            Some(&RULE)
        }
        ("packages/spill/spill-local/src/index.ts", "LocalSpillStore.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("root".into(), Node::new(Kind::String)),
("cleanupPeriodDays".into(), Node { min: Some(f64::from_bits(0x0000000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x403e000000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/spill/spill-policy/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("maxInlineTokens".into(), Node::new(Kind::Number))]) }) });
            Some(&RULE)
        }
        ("packages/ssh/ssh/src/index.ts", "SshConnection.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("host".into(), Node { required: true, ..Node::new(Kind::String) }),
("helper".into(), Node { required: true, ..Node::new(Kind::String) }),
("launch".into(), Node { required: true, ..Node::new(Kind::Union { choices: vec![Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("kind".into(), Node { required: true, ..Node::new(Kind::Const { value: Value::from("node-script") }) }),
("node".into(), Node { required: true, ..Node::new(Kind::String) }),
("bootstrapPath".into(), Node::new(Kind::String)),
("bootstrapHash".into(), Node::new(Kind::String))]) }) }, Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("kind".into(), Node { required: true, ..Node::new(Kind::Const { value: Value::from("executable") }) })]) }) }] }) }),
("helperHash".into(), Node { required: true, ..Node::new(Kind::String) }),
("workspace".into(), Node { required: true, ..Node::new(Kind::String) }),
("requestTimeoutMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x40dd4c0000000000))), ..Node::new(Kind::Number) }),
("maxFrameBytes".into(), Node { fallback: Some(Value::from(f64::from_bits(0x4190000000000000))), ..Node::new(Kind::Number) }),
("maxPending".into(), Node { fallback: Some(Value::from(f64::from_bits(0x4060000000000000))), ..Node::new(Kind::Number) }),
("leaseMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x40dd4c0000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/storage/storage-domain/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("backend".into(), Node { required: true, ..Node::new(Kind::String) }),
("routes".into(), Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Dict { inner: Box::new(Node::new(Kind::String)) }) })]) }) });
            Some(&RULE)
        }
        ("packages/storage/storage-json/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("root".into(), Node { required: true, ..Node::new(Kind::String) })]) }) });
            Some(&RULE)
        }
        ("packages/storage/storage-sqlite/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("path".into(), Node { required: true, ..Node::new(Kind::String) }),
("journalMode".into(), Node { fallback: Some(Value::from("wal")), ..Node::new(Kind::Union { choices: vec![Node { required: true, ..Node::new(Kind::Const { value: Value::from("wal") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("delete") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("truncate") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("persist") }) }] }) })]) }) });
            Some(&RULE)
        }
        ("packages/subagent/subagent-fork-in-process/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("providerName".into(), Node { fallback: Some(Value::from("fork")), ..Node::new(Kind::String) })]) }) });
            Some(&RULE)
        }
        ("packages/subagent/subagent-spawn-in-process/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("providerName".into(), Node { fallback: Some(Value::from("spawn")), ..Node::new(Kind::String) })]) }) });
            Some(&RULE)
        }
        ("packages/subagent/tool-subagent-control/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("interrupt".into(), Node { fallback: Some(Value::Bool(true)), ..Node::new(Kind::Boolean) })]) }) });
            Some(&RULE)
        }
        ("packages/subagent/tool-subagent/src/model-selection.ts", "AllowedModelRouteSchema") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("provider".into(), Node { required: true, min: Some(f64::from_bits(0x3ff0000000000000)), ..Node::new(Kind::String) }),
("model".into(), Node { required: true, min: Some(f64::from_bits(0x3ff0000000000000)), ..Node::new(Kind::String) })]) }) });
            Some(&RULE)
        }
        ("packages/team/agent-team/src/index.ts", "TeamService.Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("maxTasks".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x4070000000000000))), ..Node::new(Kind::Number) }),
("defaultEnabled".into(), Node { fallback: Some(Value::Bool(false)), ..Node::new(Kind::Boolean) })]) }) });
            Some(&RULE)
        }
        ("packages/team/tool-agent-team/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::new() }) });
            Some(&RULE)
        }
        ("packages/terminal/terminal-bash/src/config.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("backendType".into(), Node { fallback: Some(Value::from("shell")), ..Node::new(Kind::String) }),
("shellDialect".into(), Node { fallback: Some(Value::from("bash")), ..Node::new(Kind::Union { choices: vec![Node { required: true, ..Node::new(Kind::Const { value: Value::from("bash") }) }, Node { required: true, ..Node::new(Kind::Const { value: Value::from("pwsh") }) }] }) }),
("shellPath".into(), Node::new(Kind::String)),
("shellArgs".into(), Node { fallback: Some(Value::Array(vec![])), ..Node::new(Kind::Array { inner: Box::new(Node::new(Kind::String)) }) }),
("rows".into(), Node { fallback: Some(Value::from(f64::from_bits(0x4044000000000000))), ..Node::new(Kind::Number) }),
("cols".into(), Node { fallback: Some(Value::from(f64::from_bits(0x4064000000000000))), ..Node::new(Kind::Number) }),
("scrollbackLines".into(), Node { fallback: Some(Value::from(f64::from_bits(0x40c3880000000000))), ..Node::new(Kind::Number) }),
("scrollbackMaxBytes".into(), Node { fallback: Some(Value::from(f64::from_bits(0x4150000000000000))), ..Node::new(Kind::Number) }),
("maxReadBytes".into(), Node { fallback: Some(Value::from(f64::from_bits(0x4110000000000000))), ..Node::new(Kind::Number) }),
("pollIntervalMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x4049000000000000))), ..Node::new(Kind::Number) }),
("exactProbeAfterMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x4062c00000000000))), ..Node::new(Kind::Number) }),
("idleSilenceMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x40a7700000000000))), ..Node::new(Kind::Number) }),
("handoffGraceMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x407f400000000000))), ..Node::new(Kind::Number) }),
("promptTailGraceMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x0000000000000000))), ..Node::new(Kind::Number) }),
("timeoutMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x40dd4c0000000000))), ..Node::new(Kind::Number) }),
("disposeGraceMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x40a7700000000000))), ..Node::new(Kind::Number) })]) }) });
            Some(&RULE)
        }
        ("packages/typert/loader/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("packages".into(), Node { fallback: Some(Value::Array(vec![])), ..Node::new(Kind::Array { inner: Box::new(Node { min: Some(f64::from_bits(0x3ff0000000000000)), ..Node::new(Kind::String) }) }) })]) }) });
            Some(&RULE)
        }
        ("packages/web/web-fetch-http/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("maxResponseBytes".into(), Node { fallback: Some(Value::from(f64::from_bits(0x415312d000000000))), ..Node::new(Kind::Number) }),
("maxBodyChars".into(), Node { fallback: Some(Value::from(f64::from_bits(0x40f86a0000000000))), ..Node::new(Kind::Number) }),
("timeoutMs".into(), Node { fallback: Some(Value::from(f64::from_bits(0x40dd4c0000000000))), ..Node::new(Kind::Number) }),
("maxRedirects".into(), Node { fallback: Some(Value::from(f64::from_bits(0x4014000000000000))), ..Node::new(Kind::Number) }),
("userAgent".into(), Node { fallback: Some(Value::from("deepseek-harness/0.0.1 (+https://github.com/deepseek-ai)")), ..Node::new(Kind::String) })]) }) });
            Some(&RULE)
        }
        ("packages/workflow/tool-workflow/src/index.ts", "Config") => {
            static RULE: LazyLock<Node> = LazyLock::new(|| Node { fallback: Some(Value::Object(Map::new())), ..Node::new(Kind::Object { fields: IndexMap::from([("toolName".into(), Node { fallback: Some(Value::from("workflow")), ..Node::new(Kind::String) }),
("maxResultChars".into(), Node { min: Some(f64::from_bits(0x3ff0000000000000)), step: Some(f64::from_bits(0x3ff0000000000000)), fallback: Some(Value::from(f64::from_bits(0x40e86a0000000000))), ..Node::new(Kind::Number) }),
("enableRunInBackground".into(), Node { fallback: Some(Value::Bool(true)), ..Node::new(Kind::Boolean) })]) }) });
            Some(&RULE)
        }
        _ => None,
    }
}
