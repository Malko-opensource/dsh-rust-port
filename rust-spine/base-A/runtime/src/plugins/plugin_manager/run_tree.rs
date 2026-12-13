//! packages/boot/plugin-manager/src/run-tree.ts: waiting for one package
//! run's process tree to disappear before its caller touches the profile.
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

const TREE_WAIT_MS: u64 = 5_000;
const TREE_POLL_MS: u64 = 15;

/// The process (or process group) one run occupies (`RunTree`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunTree {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pid: Option<i64>,
    pub grouped: bool,
}

/// Injectable process operations (`RunTreeInternals`).
#[derive(Default)]
pub struct RunTreeInternals<'a> {
    pub platform: Option<&'a str>,
    /// Liveness probe; `Err` is a thrown probe (`process.kill(target, 0)`).
    pub alive: Option<&'a mut (dyn FnMut(i64) -> Result<bool, ()> + Send)>,
    pub wait_ms: Option<u64>,
}

/// `process.platform`.
pub fn host_platform() -> &'static str {
    match std::env::consts::OS {
        "windows" => "win32",
        "macos" => "darwin",
        other => other,
    }
}

/// `leadsOwnGroup(execution, platform)`.
pub fn leads_own_group(service: bool, platform: &str) -> bool {
    service && platform != "win32"
}

fn default_alive(target: i64) -> Result<bool, ()> {
    #[cfg(unix)]
    {
        let Ok(target) = libc::pid_t::try_from(target) else { return Err(()) };
        // SAFETY: signal 0 only probes the target.
        if unsafe { libc::kill(target, 0) } == 0 {
            Ok(true)
        } else {
            Err(())
        }
    }
    #[cfg(not(unix))]
    {
        let _ = target;
        Err(())
    }
}

/// `treeAlive(tree, internals)`.
pub fn tree_alive(tree: RunTree, internals: &mut RunTreeInternals) -> bool {
    let Some(pid) = tree.pid else { return false };
    let platform: &str = match internals.platform {
        Some(platform) => platform,
        None => host_platform(),
    };
    let target = if platform != "win32" && tree.grouped { -pid } else { pid };
    let result = match internals.alive.as_mut() {
        Some(alive) => alive(target),
        None => default_alive(target),
    };
    result.unwrap_or(false)
}

/// `awaitTreeGone(tree, internals)`.
pub async fn await_tree_gone(tree: RunTree, mut internals: RunTreeInternals<'_>) {
    let deadline = Instant::now() + Duration::from_millis(internals.wait_ms.unwrap_or(TREE_WAIT_MS));
    while tree_alive(tree, &mut internals) {
        if Instant::now() >= deadline {
            return;
        }
        tokio::time::sleep(Duration::from_millis(TREE_POLL_MS)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(pid: Option<i64>, grouped: bool) -> RunTree {
        RunTree { pid, grouped }
    }

    #[test]
    fn decides_group_leadership() {
        for (service, platform, expected) in
            [(true, "linux", true), (true, "darwin", true), (true, "win32", false), (false, "linux", false), (false, "win32", false)]
        {
            assert_eq!(leads_own_group(service, platform), expected, "{service} {platform}");
        }
    }

    #[tokio::test]
    async fn waits_for_a_tree_that_disappears() {
        let mut alive = true;
        let mut probe = |_| {
            let first = alive;
            alive = false;
            Ok(first)
        };
        await_tree_gone(tree(Some(42), true), RunTreeInternals { platform: Some("linux"), alive: Some(&mut probe), wait_ms: None }).await;
        assert!(!alive);
    }

    #[tokio::test]
    async fn probes_the_group_a_run_leads_and_the_process_it_does_not() {
        let mut probes = Vec::new();
        for (grouped, platform) in [(true, "linux"), (false, "linux"), (true, "win32")] {
            let mut probe = |target| {
                probes.push(target);
                Ok(false)
            };
            await_tree_gone(tree(Some(42), grouped), RunTreeInternals { platform: Some(platform), alive: Some(&mut probe), wait_ms: None })
                .await;
        }
        assert_eq!(probes, [-42, 42, 42]);
    }

    #[tokio::test]
    async fn returns_at_once_without_a_pid_or_for_a_vanished_process() {
        let mut never = |_| -> Result<bool, ()> { panic!("never probed") };
        await_tree_gone(tree(None, true), RunTreeInternals { alive: Some(&mut never), ..Default::default() }).await;
        await_tree_gone(tree(Some(99_999_999), false), RunTreeInternals::default()).await;
        await_tree_gone(tree(Some(99_999_999), false), RunTreeInternals { platform: Some("linux"), ..Default::default() }).await;
    }

    #[tokio::test]
    async fn gives_up_on_a_tree_that_never_disappears() {
        let mut always = |_| Ok(true);
        await_tree_gone(tree(Some(42), true), RunTreeInternals { platform: Some("linux"), alive: Some(&mut always), wait_ms: Some(0) })
            .await;
    }
}
