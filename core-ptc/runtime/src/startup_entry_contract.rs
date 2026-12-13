// Generated from Loader validation and app-boot startup policy.
pub(crate) const INSERT_ID_DIGITS: usize = 8;
pub(super) const ROOT_ID: &str = "include";
pub(super) const ROOT_MODULE: &str = "cordis:include";
pub(super) const ROOT_TOP_LEVEL: &str = "config file must be a top-level array";
pub(super) const ROOT_ENTRY_OBJECT: &str = "entry must be an object";
pub(super) const ROOT_CONFIG_ERROR: &str = "ConfigFileError";
pub(super) const ROOT_MISSING: &str = "config file not found: ";
pub(super) const ROOT_BASE_SUFFIX: &str = "/";
pub(super) const ROOT_FAILED_STATE: u8 = 3;
pub(super) const RULES: &[Rule] = &[
    Rule::Field { key: "id", expected: "a string", predicate: Predicate::Text, required: false, group_only: false },
    Rule::Field { key: "name", expected: "a string", predicate: Predicate::Text, required: true, group_only: false },
    Rule::Field { key: "group", expected: "a boolean", predicate: Predicate::Bool, required: false, group_only: false },
    Rule::Field { key: "disabled", expected: "a boolean", predicate: Predicate::Disabled, required: false, group_only: false },
    Rule::Field { key: "config", expected: "an array", predicate: Predicate::List, required: true, group_only: true },
    Rule::Field { key: "inject", expected: "an array or an object", predicate: Predicate::Inject, required: false, group_only: false },
    Rule::InjectElements,
    Rule::Field { key: "intercept", expected: "an object", predicate: Predicate::Mapping, required: false, group_only: false },
    Rule::Field { key: "isolate", expected: "an object", predicate: Predicate::Mapping, required: false, group_only: false },
    Rule::IsolateValues,
];
pub(super) const REQUIRED: &[&str] = &[
    "agent-loop",
    "tool-registry-native",
    "tool-registry-ptc",
    "webserver",
    "web-runtime",
    "modules",
    "connection",
    "headless-runner",
    "acp",
    "sdk-jsonrpc-server",
];
pub(super) const SKIPPED: [&str; 4] = ["dsh", ": skipping profile bundle ", ": ", "\n"];
