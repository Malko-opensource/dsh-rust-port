//! The quit roster check every shell runs before it stops the Host: which
//! tasks are active or scheduled, inspected on the host thread.
use ported_runtime::desktop_tasks::{Inspection, DEADLINE_MS};
use std::time::Duration;

/// Inspect the task roster of `host` (none: no published Host). The roster is
/// Host state: it is inspected on the host thread, where the deadline also
/// drops an inspection that has not answered.
pub async fn inspection(
    host: Option<crate::backend::HostRef>,
) -> Option<Result<Inspection, String>> {
    let host = host?;
    let inspection = host.spawn(|host| async move {
        tokio::time::timeout(
            Duration::from_millis(DEADLINE_MS),
            host.quit_inspection.inspect(),
        )
        .await
    });
    Some(match inspection.await {
        Ok(Ok(result)) => result,
        Ok(Err(_)) => Err("desktop quit: inspection timed out".into()),
        Err(error) => Err(error.to_string()),
    })
}

/// The quit dialog row for an inspection: 0 no Host, 1 unavailable, then
/// 2 + active + 2 * scheduled.
pub fn decision_row(result: Option<Result<Inspection, String>>) -> usize {
    match result {
        None => 0,
        Some(Err(error)) => {
            eprintln!("desktop quit: task inspection unavailable: {error}");
            1
        }
        Some(Ok(view)) => {
            2 + usize::from(view.active_tasks) + 2 * usize::from(view.scheduled_tasks)
        }
    }
}
