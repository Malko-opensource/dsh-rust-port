use std::{error::Error, path::Path};

#[path = "main_failure_contract.rs"]
mod contract;

pub(crate) fn record(details: &str) {
    if let Some(path) = std::env::var_os(contract::DIAGNOSTIC_FILE) {
        write(Path::new(&path), details);
    }
}

fn write(path: &Path, details: &str) {
    let _ = std::fs::write(path, format!("{details}\n"));
}

pub(crate) fn abort(error: &(dyn Error + 'static)) -> ! {
    eprintln!("dsh desktop: {error}");
    record(&ported_runtime::desktop_recovery::inspect_native_error(
        error,
    ));
    std::process::exit(contract::EXIT_CODE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overrides_the_requested_file_and_does_not_create_missing_parents() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("startup.log");
        std::fs::write(&path, "long stale diagnostic").unwrap();
        write(&path, "Error: startup\n[cause]: unavailable");
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            "Error: startup\n[cause]: unavailable\n",
        );
        let absent = root.path().join("absent");
        write(&absent.join("startup.log"), "Error");
        assert!(!absent.exists());
    }
}
