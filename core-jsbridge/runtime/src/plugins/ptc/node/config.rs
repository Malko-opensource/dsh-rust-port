//! Execution mode, limits and launch choice of the Node PTC provider
//! (`config.ts`, `configuration.ts`, `launch.ts`) and the selected program
//! syntax with its model guidance (`execution.ts` `resolveMode`).
use super::super::seam::PtcProgramFormat;
use crate::plugins::shell::signal::MAX_TIMER_DELAY_MS;
use serde_json::Value;

/// `executionMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExecutionMode {
    PerCall,
    PersistentInMemory,
    VmScript,
}

impl ExecutionMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PerCall => "per-call",
            Self::PersistentInMemory => "persistent-in-memory",
            Self::VmScript => "vm-script",
        }
    }
}

/// `LaunchConfig`, resolved. The port has no embedded carrier: the local
/// default is a separately installed Node (`$DSH_NODE` or `node`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Launch {
    pub executable: String,
    /// Absolute preinstalled bootstrap; `None` uses the packaged bootstrap.
    pub bootstrap_path: Option<String>,
}

/// `ResolvedConfig`.
#[derive(Clone, Debug, PartialEq)]
pub struct NodeConfig {
    pub execution_mode: ExecutionMode,
    pub script_persistence: bool,
    pub repl_scoped: bool,
    pub timeout_ms: f64,
    pub max_timeout_ms: f64,
    pub max_output_bytes: f64,
    pub max_old_generation_size_mb: f64,
    pub max_message_bytes: f64,
    pub max_pending_calls: f64,
    pub stop_grace_ms: f64,
    pub grace_ms: f64,
    pub launch: Launch,
}

/// `SCOPED_REPL_BY_DEFAULT`.
const SCOPED_REPL_BY_DEFAULT: bool = true;

/// `resolvePersistentExecution(programFormat)`: (executionMode, scriptPersistence, replScoped).
pub fn resolve_persistent_execution(format: PtcProgramFormat) -> (ExecutionMode, bool, bool) {
    match format {
        PtcProgramFormat::Script => (ExecutionMode::VmScript, true, false),
        PtcProgramFormat::FunctionBody | PtcProgramFormat::Repl => {
            (ExecutionMode::PersistentInMemory, false, SCOPED_REPL_BY_DEFAULT)
        }
        PtcProgramFormat::ScopedRepl => (ExecutionMode::PersistentInMemory, false, true),
    }
}

fn number(config: &Value, key: &str, default: f64) -> Result<f64, String> {
    match config.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(value) => value
            .as_f64()
            .ok_or_else(|| format!("ptc-runtime-node: config.{key} must be a number")),
    }
}

fn boolean(config: &Value, key: &str) -> Result<Option<bool>, String> {
    match config.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(b)) => Ok(Some(*b)),
        Some(_) => Err(format!("ptc-runtime-node: config.{key} must be a boolean")),
    }
}

/// The default executable: `$DSH_NODE`, else `node` (E-171; the desktop will
/// bundle Node later).
pub fn default_node() -> String {
    std::env::var("DSH_NODE").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| "node".into())
}

fn launch(config: &Value) -> Result<Launch, String> {
    let launch = match config.get("launch") {
        None | Some(Value::Null) => return Ok(Launch { executable: default_node(), bootstrap_path: None }),
        Some(launch) => launch,
    };
    let kind = launch["kind"].as_str().unwrap_or_default();
    let executable = launch["executable"]
        .as_str()
        .ok_or("ptc-runtime-node: launch.executable must be a string")?
        .to_owned();
    if executable.is_empty() {
        return Err("ptc-runtime-node: launch.executable must be non-empty".into());
    }
    match kind {
        "node-script" => {
            let bootstrap_path = match launch.get("bootstrapPath") {
                None | Some(Value::Null) => None,
                Some(path) => Some(path.as_str().ok_or("ptc-runtime-node: launch.bootstrapPath must be a string")?.to_owned()),
            };
            if bootstrap_path.as_deref().is_some_and(|path| !std::path::Path::new(path).is_absolute()) {
                return Err("ptc-runtime-node: launch.bootstrapPath must be absolute".into());
            }
            Ok(Launch { executable, bootstrap_path })
        }
        // Known difference: the Rust host carries no embedded Node worker.
        "embedded" => Err("ptc-runtime-node: launch.kind \"embedded\" is unavailable in this build; use \"node-script\"".into()),
        _ => Err("ptc-runtime-node: launch.kind must be \"node-script\" or \"embedded\"".into()),
    }
}

impl NodeConfig {
    /// Loader defaults, `resolveReplScoped`, `resolveLaunch` and `validateConfig`.
    pub fn parse(config: &Value) -> Result<Self, String> {
        let execution_mode = match config.get("executionMode") {
            None | Some(Value::Null) => ExecutionMode::PersistentInMemory,
            Some(Value::String(mode)) => match mode.as_str() {
                "per-call" => ExecutionMode::PerCall,
                "persistent-in-memory" => ExecutionMode::PersistentInMemory,
                "vm-script" => ExecutionMode::VmScript,
                other => return Err(format!("ptc-runtime-node: unknown executionMode {other:?}")),
            },
            Some(_) => return Err("ptc-runtime-node: config.executionMode must be a string".into()),
        };
        let script_persistence = boolean(config, "scriptPersistence")?.unwrap_or(false);
        let repl_scoped = boolean(config, "replScoped")?.unwrap_or(
            execution_mode == ExecutionMode::PersistentInMemory
                && resolve_persistent_execution(PtcProgramFormat::FunctionBody).2,
        );
        let resolved = Self {
            execution_mode,
            script_persistence,
            repl_scoped,
            timeout_ms: number(config, "timeoutMs", 120_000.0)?,
            max_timeout_ms: number(config, "maxTimeoutMs", 600_000.0)?,
            max_output_bytes: number(config, "maxOutputBytes", 67_108_864.0)?,
            max_old_generation_size_mb: number(config, "maxOldGenerationSizeMb", 512.0)?,
            max_message_bytes: number(config, "maxMessageBytes", 134_217_728.0)?,
            max_pending_calls: number(config, "maxPendingCalls", 128.0)?,
            stop_grace_ms: number(config, "stopGraceMs", 3_000.0)?,
            grace_ms: number(config, "graceMs", 3_000.0)?,
            launch: launch(config)?,
        };
        resolved.validate()?;
        Ok(resolved)
    }

    /// `validateConfig`.
    fn validate(&self) -> Result<(), String> {
        if self.script_persistence && self.execution_mode != ExecutionMode::VmScript {
            return Err("ptc-runtime-node: scriptPersistence requires executionMode: vm-script".into());
        }
        if self.repl_scoped && self.execution_mode != ExecutionMode::PersistentInMemory {
            return Err("ptc-runtime-node: replScoped requires executionMode: persistent-in-memory".into());
        }
        // Object.entries order of the loader-defaulted config.
        for (key, value) in [
            ("timeoutMs", self.timeout_ms),
            ("maxTimeoutMs", self.max_timeout_ms),
            ("maxOutputBytes", self.max_output_bytes),
            ("maxOldGenerationSizeMb", self.max_old_generation_size_mb),
            ("maxMessageBytes", self.max_message_bytes),
            ("maxPendingCalls", self.max_pending_calls),
            ("stopGraceMs", self.stop_grace_ms),
            ("graceMs", self.grace_ms),
        ] {
            if !value.is_finite() || value <= 0.0 {
                return Err(format!("ptc-runtime-node: {key} must be positive and finite"));
            }
        }
        for (key, value) in [
            ("timeoutMs", self.timeout_ms),
            ("maxTimeoutMs", self.max_timeout_ms),
            ("graceMs", self.grace_ms),
            ("stopGraceMs", self.stop_grace_ms),
        ] {
            if value > MAX_TIMER_DELAY_MS {
                return Err(format!("ptc-runtime-node: {key} exceeds the supported timer range"));
            }
        }
        let safe = |n: f64| n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0;
        if !safe(self.max_output_bytes) || self.max_output_bytes < 4.0 {
            return Err("ptc-runtime-node: maxOutputBytes must be an integer of at least 4".into());
        }
        if !safe(self.max_message_bytes) {
            return Err("ptc-runtime-node: maxMessageBytes must be an integer".into());
        }
        if !safe(self.max_pending_calls) {
            return Err("ptc-runtime-node: maxPendingCalls must be an integer".into());
        }
        if !safe(self.max_old_generation_size_mb) {
            return Err("ptc-runtime-node: maxOldGenerationSizeMb must be an integer".into());
        }
        Ok(())
    }
}

/// Program syntax, retention and model guidance (`ExecutionMode` of execution.ts).
#[derive(Clone, Debug, PartialEq)]
pub struct Mode {
    pub format: PtcProgramFormat,
    pub retains_state: bool,
    pub execution_instructions: String,
}

const OUTPUT_INSTRUCTIONS: &str = concat!(
    "Use inspect(...values) to display output. Do not use console.",
    " Use the raw form of a template literal only for short text whose backslashes must stay exactly as written, such as a regular expression;",
    " write other text, in particular file contents and commands, as ordinary strings.",
    " Write file contents as an array of quoted strings, one line each, joined with newlines; never as one template literal.",
);

const RETAINED_STATE_INSTRUCTIONS: &str = "Timeout and cancellation results say whether retained variables were preserved or cleared. Restart, sandbox changes, or process failure clears them. Recreate missing variables and resources; conversation history does not restore state. Earlier mutations and tool effects are not rolled back. Approved sandbox escalations use a fresh environment and discard its variables afterward. Do not redeclare existing let, const, or class names; reuse mutable bindings or choose new names. Await tools and cleanup before the program ends; unfinished tools reject. After completion, timeout, or cancellation, new tool calls are rejected and captured output is discarded; background work may still change state. Await child-process completion before the program ends; raw output belongs to the active evaluation.";

const SCOPED_REPL_HEAD: &str = "The program contains TypeScript REPL statements; only erasable syntax is accepted, with no enum or namespaces. Type annotations are advisory. Top-level declarations and await are supported; top-level return is not supported. ";
const SCOPED_REPL_TAIL: &str = " The program runs in strict mode: assigning an undeclared name throws, so use globalThis for intentional globals; eval and new Function are unavailable. Variables, functions, and imported modules remain in memory for this Agent across calls. Each call runs one program in its own top-level scope. Its top-level let, const, var, class, and function declarations, and the names it received from earlier programs, are copied into the top-level scope of later programs: later programs receive copies of these variables, not references to them, so an object they hold is still shared. In one program, either use a copied name or declare it again; do not declare a name and also use its copied value. Assigning to a copied name, even one declared with const, changes only this program's copy, which later programs receive. Do not declare var inside blocks; a block-level var changes which value later programs copy. Functions and still-running code from earlier programs keep the values they captured, and assignments they make later are not copied; keep shared mutable state in objects. If a program fails before a declaration of an existing name finishes, later programs keep that name's earlier value. Use await import(...) for modules; require and module are unavailable. Relative import specifiers resolve from the working directory of this environment's first program, while process.cwd() and relative file paths follow each program's working directory. Direct filesystem access follows the environment's launch-time sandbox policy; process.env starts empty. Timeout and cancellation results say whether retained variables were preserved or cleared. Restart, sandbox changes, or process failure clears them. Recreate missing variables and resources; conversation history does not restore state. Earlier mutations and tool effects are not rolled back. Approved sandbox escalations use a fresh environment and discard its variables afterward. Await tools and cleanup before the program ends; unfinished tools reject. After completion, timeout, or cancellation, new tool calls are rejected and captured output is discarded; background work may still change state. Await child-process completion before the program ends; raw output belongs to the active evaluation.";

/// `resolveMode(config)`.
pub fn resolve_mode(config: &NodeConfig) -> Mode {
    match config.execution_mode {
        ExecutionMode::PerCall => Mode {
            format: PtcProgramFormat::FunctionBody,
            retains_state: false,
            execution_instructions: format!(
                "The program is the body of an async TypeScript function; only erasable syntax is accepted, with no enum or namespaces. Type annotations are advisory. Top-level await and return are supported. {OUTPUT_INSTRUCTIONS} Each call runs in a fresh Node process. Node APIs are available through await import(...). Relative paths use the supplied working directory; process.env starts empty. Direct filesystem access follows this execution's sandbox policy."
            ),
        },
        ExecutionMode::PersistentInMemory if config.repl_scoped => Mode {
            format: PtcProgramFormat::ScopedRepl,
            retains_state: true,
            execution_instructions: format!("{SCOPED_REPL_HEAD}{OUTPUT_INSTRUCTIONS}{SCOPED_REPL_TAIL}"),
        },
        ExecutionMode::PersistentInMemory => Mode {
            format: PtcProgramFormat::Repl,
            retains_state: true,
            execution_instructions: format!(
                "The program contains TypeScript REPL statements; only erasable syntax is accepted, with no enum or namespaces. Type annotations are advisory. Top-level declarations and await are supported; top-level return is not supported. {OUTPUT_INSTRUCTIONS} Variables, functions, and imported modules remain in memory for this Agent across calls. Use await import(...) for modules. Direct filesystem access follows the environment's launch-time sandbox policy; process.env starts empty. {RETAINED_STATE_INSTRUCTIONS}"
            ),
        },
        ExecutionMode::VmScript => {
            let persistent = config.script_persistence;
            let lifetime = if persistent {
                "Variables, functions, and imported modules remain in memory for this Agent across calls."
            } else {
                "Each call runs in a fresh Node process."
            };
            let file_policy = if persistent {
                "Direct filesystem access follows the environment's launch-time sandbox policy; process.env starts empty."
            } else {
                "Direct filesystem access follows this execution's sandbox policy; process.env starts empty."
            };
            let asynchronous_failure = format!(
                "Await asynchronous work: an uncaught callback exception or unhandled rejection terminates the process{}",
                if persistent { " and clears its variables." } else { "." }
            );
            let recovery = if persistent {
                format!(" {RETAINED_STATE_INSTRUCTIONS} If a native top-level let, const, or class initializer throws, its name may remain permanently uninitialized; use a new name or restart the environment.")
            } else {
                String::new()
            };
            Mode {
                format: PtcProgramFormat::Script,
                retains_state: persistent,
                execution_instructions: format!(
                    "The program contains TypeScript script statements; only erasable syntax is accepted, with no enum or namespaces. Type annotations are advisory. Top-level declarations and await are supported; top-level return is not supported. {OUTPUT_INSTRUCTIONS} The final expression is awaited if it is a Promise. {lifetime} Use await import(...) for modules. Relative paths use the supplied working directory. {file_policy} {asynchronous_failure} Values from bindings and imports can belong to another realm; use Array.isArray for arrays and the supplied binding error classes for failures, because instanceof Array or Error may be false.{recovery}"
                ),
            }
        }
    }
}

/// `clampTimeout(requested, default, max, label)` of dsh-timeout.
pub fn clamp_timeout(requested: Option<f64>, default: f64, max: f64, label: &str) -> Result<f64, String> {
    let Some(requested) = requested else {
        return Ok(default.min(max));
    };
    if !requested.is_finite() || requested <= 0.0 {
        return Err(format!("{label} must be a positive finite number"));
    }
    Ok(requested.min(max))
}
