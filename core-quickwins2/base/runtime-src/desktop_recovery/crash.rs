use super::contract;
use chrono::{DateTime, SecondsFormat, Utc};
use std::{
    collections::VecDeque,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

#[path = "crash_contract.rs"]
mod generated;

pub use generated::{CrashPhase, CrashSource};

/// Retain a native error's cause chain before its owner is dropped. Rust I/O
/// errors expose the operating-system code separately from the display text.
pub fn inspect_native_error(error: &(dyn std::error::Error + 'static)) -> String {
    use std::fmt::Write as _;
    let mut output = format!("Error: {error}");
    let mut seen = Vec::with_capacity(generated::INSPECT_DEPTH + 1);
    let mut current = Some(error);
    while let Some(item) = current {
        if seen.iter().any(|&previous| std::ptr::eq(item, previous)) {
            output.push_str("\n[cause]: [Circular]");
            break;
        }
        if seen.len() > generated::INSPECT_DEPTH {
            output.push_str("\n[cause]: [Error]");
            break;
        }
        if !seen.is_empty() {
            let _ = write!(output, "\n[cause]: {item}");
        }
        if let Some(code) = item
            .downcast_ref::<io::Error>()
            .and_then(io::Error::raw_os_error)
        {
            let _ = write!(output, "\n  os error: {code}");
        }
        if let Some(native) = item.downcast_ref::<crate::error_classes::NativeError>() {
            for (key, value) in &native.fields {
                if let Some(value) = value {
                    let _ = write!(output, "\n  {key}: {}", String::from_utf16_lossy(&value.0));
                }
            }
        }
        seen.push(item);
        current = item.source();
    }
    output
}

pub struct RendererConsoleTail {
    lines: VecDeque<String>,
    bytes: usize,
    limit: usize,
}

impl Default for RendererConsoleTail {
    fn default() -> Self {
        Self::new(contract::RENDERER_CONSOLE_MAX_BYTES)
    }
}

impl RendererConsoleTail {
    pub fn new(limit: usize) -> Self {
        Self {
            lines: VecDeque::new(),
            bytes: 0,
            limit,
        }
    }

    pub fn push(&mut self, line: String) {
        self.bytes += line.len();
        self.lines.push_back(line);
        while self.lines.len() > 1 && self.bytes > self.limit {
            self.bytes -= self.lines.pop_front().unwrap().len();
        }
    }

    pub fn snapshot(&self) -> Vec<String> {
        self.lines.iter().cloned().collect()
    }
}

pub struct CrashApp<'a> {
    pub name: &'a str,
    pub version: &'a str,
    pub platform: &'a str,
    pub arch: &'a str,
    pub shell: &'a str,
    pub runtime: &'a str,
    pub locale: &'a str,
    pub pid: u32,
}

pub struct CrashReport<'a> {
    pub time: DateTime<Utc>,
    pub source: CrashSource,
    pub phase: CrashPhase,
    /// Native diagnostic text; retain any stack, error properties or causes supplied by the owner.
    pub error: &'a str,
    pub host_diagnostic: Option<&'a str>,
    pub renderer_console: &'a [String],
    pub operation_history_planned: bool,
    pub app: CrashApp<'a>,
}

impl CrashReport<'_> {
    fn iso(&self) -> String {
        self.time.to_rfc3339_opts(SecondsFormat::Millis, true)
    }

    pub fn file_name(&self) -> String {
        format!(
            "{}{}-{}.log",
            contract::REPORT_PREFIX,
            self.iso().replace([':', '.'], "-"),
            self.source.name()
        )
    }

    pub fn render(&self) -> String {
        let limit = contract::ERROR_SECTION_MAX_CHARS;
        let mut chars = self.error.encode_utf16();
        let text: Vec<u16> = chars.by_ref().take(limit).collect();
        let mut bounded = String::from_utf16_lossy(&text);
        if chars.next().is_some() {
            bounded.push_str(&format!("\n… (error section cut at {limit} characters)"));
        }
        generated::render(self, &self.iso(), &bounded)
    }

    pub fn write(&self, dir: &Path) -> io::Result<PathBuf> {
        crate::atomic_write::mkdir(dir, Some(0o700))?;
        let path = dir.join(self.file_name());
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(&path)?;
        file.write_all(self.render().as_bytes())?;
        Ok(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{error::Error, fmt};

    #[derive(Debug)]
    struct Fault(Option<io::Error>);
    impl fmt::Display for Fault {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("host unavailable")
        }
    }
    impl Error for Fault {
        fn source(&self) -> Option<&(dyn Error + 'static)> {
            match &self.0 {
                Some(e) => Some(e),
                None => Some(self),
            }
        }
    }

    #[test]
    fn preserve_native_cause_and_numeric_os_code() {
        let details = inspect_native_error(&Fault(Some(io::Error::from_raw_os_error(5))));
        assert!(details.starts_with("Error: host unavailable\n[cause]: "));
        assert!(details.contains("os error: 5"));
    }

    #[test]
    fn circular_native_source_does_not_replace_the_original_diagnostic() {
        assert_eq!(
            inspect_native_error(&Fault(None)),
            "Error: host unavailable\n[cause]: [Circular]"
        );
    }
}
