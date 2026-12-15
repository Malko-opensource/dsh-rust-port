use crate::browser_guest_contract::{GuestOwnerEvent, MAX_WORKSPACE_UNITS, PARTITION_PREFIX};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::Mutex;
use tauri::{Manager, State, Webview};
use uuid::Uuid;

#[derive(Serialize)]
pub(crate) struct Reservation {
    pub(crate) lease: String,
    pub(crate) partition: String,
}

struct GuestLease {
    owner: String,
    partition: String,
    attached: bool,
}

#[derive(Default)]
struct Registry {
    partitions: HashMap<Vec<u16>, String>,
    leases: HashMap<String, GuestLease>,
}

impl Registry {
    fn acquire(&mut self, owner: &str, workspace: Option<Vec<u16>>) -> Result<Reservation, String> {
        let workspace = workspace
            .filter(|key| !key.is_empty() && key.len() <= MAX_WORKSPACE_UNITS)
            .ok_or("desktop browser: a workspace storage identity is required")?;
        let partition = self
            .partitions
            .entry(workspace)
            .or_insert_with(|| format!("{PARTITION_PREFIX}{}", Uuid::new_v4()));
        let id = Uuid::new_v4().to_string();
        let lease = GuestLease {
            owner: owner.to_owned(),
            attached: false,
            partition: partition.clone(),
        };
        let reservation = Reservation {
            lease: id.clone(),
            partition: lease.partition.clone(),
        };
        self.leases.insert(id, lease);
        Ok(reservation)
    }

    fn release(&mut self, owner: &str, id: Option<Vec<u16>>) -> Result<(), String> {
        let id = id.ok_or("desktop browser: invalid guest lease")?;
        let Ok(key) = String::from_utf16(&id) else {
            return Ok(());
        };
        if let Some(lease) = self.leases.get(&key) {
            if lease.owner != owner {
                return Err("desktop browser: guest belongs to another window".into());
            }
            self.leases.remove(&key);
        }
        Ok(())
    }

    fn release_owner(&mut self, owner: &str) -> Vec<String> {
        let mut retired = Vec::new();
        self.leases.retain(|id, lease| {
            if lease.owner != owner {
                return true;
            }
            retired.push(id.clone());
            false
        });
        retired
    }
}

#[derive(Default)]
pub(crate) struct BrowserGuests {
    registry: Mutex<Registry>,
    pub(crate) creating: tokio::sync::Mutex<()>,
}

impl BrowserGuests {
    pub(crate) fn acquire(
        &self,
        owner: &str,
        workspace: Option<Vec<u16>>,
    ) -> Result<Reservation, String> {
        self.registry
            .lock()
            .expect("browser registry poisoned")
            .acquire(owner, workspace)
    }

    pub(crate) fn attach(&self, owner: &str, id: &str, partition: &str) -> Result<(), String> {
        let mut registry = self.registry.lock().expect("browser registry poisoned");
        let lease = registry
            .leases
            .get_mut(id)
            .ok_or("Unknown guest reservation")?;
        if lease.owner != owner || lease.partition != partition || lease.attached {
            return Err("Invalid browser guest attachment".into());
        }
        lease.attached = true;
        Ok(())
    }

    pub(crate) fn owns(&self, owner: &str, id: &str) -> bool {
        self.registry
            .lock()
            .expect("browser registry poisoned")
            .leases
            .get(id)
            .is_some_and(|lease| lease.owner == owner && lease.attached)
    }

    pub(crate) async fn close_workspace_for_update(&self, app: &tauri::AppHandle) -> Result<(), String> {
        let ids = self.registry.lock().expect("browser registry poisoned").release_owner("main");
        crate::browser_surface::close_for_update(app, ids).await
    }

    pub(crate) fn owner_event(&self, owner: &str, app: &tauri::AppHandle, event: GuestOwnerEvent) {
        if !event.ends_leases() {
            return;
        }
        let ids = self
            .registry
            .lock()
            .expect("browser registry poisoned")
            .release_owner(owner);
        crate::browser_surface::retire_owner(app, ids);
    }
}

#[tauri::command]
pub(crate) async fn browser_acquire(
    webview: Webview,
    workspace: Option<Vec<u16>>,
) -> Result<Reservation, String> {
    if webview.label() != "main" {
        return Err("Unknown workspace window".into());
    }
    #[cfg(windows)]
    {
        crate::browser_surface::acquire(&webview, workspace).await
    }
    #[cfg(not(windows))]
    {
        webview
            .state::<BrowserGuests>()
            .acquire(webview.label(), workspace)
    }
}

#[tauri::command]
pub(crate) async fn browser_release(
    webview: Webview,
    guests: State<'_, BrowserGuests>,
    lease: Option<Vec<u16>>,
) -> Result<(), String> {
    if webview.label() != "main" {
        return Err("Unknown workspace window".into());
    }
    let key = lease.as_ref().and_then(|s| String::from_utf16(s).ok());
    guests
        .registry
        .lock()
        .expect("browser registry poisoned")
        .release(webview.label(), lease)?;
    if let Some(key) = key {
        crate::browser_surface::close(&webview, key).await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabs_share_only_the_workspace_partition_until_process_exit() {
        let mut registry = Registry::default();
        let workspace = Some(vec![0xd800, 42]);
        let first = registry.acquire("main", workspace.clone()).unwrap();
        let second = registry.acquire("main", workspace.clone()).unwrap();
        assert_ne!(first.lease, second.lease);
        assert_eq!(first.partition, second.partition);
        assert_ne!(
            first.partition,
            registry
                .acquire("main", Some(vec![0xfffd, 42]))
                .unwrap()
                .partition
        );
        let id = || Some(first.lease.encode_utf16().collect());
        assert!(registry.release("different", id()).is_err());
        assert!(registry.leases.contains_key(&first.lease));
        registry.release("main", id()).unwrap();
        registry.release("main", id()).unwrap();
        registry.release_owner("main");
        assert!(registry.leases.is_empty());
        assert_eq!(
            first.partition,
            registry
                .acquire("main", workspace.clone())
                .unwrap()
                .partition
        );
        assert_ne!(
            first.partition,
            Registry::default()
                .acquire("main", workspace)
                .unwrap()
                .partition
        );
    }

    #[test]
    fn an_attachment_expires_with_its_lease() {
        let guests = BrowserGuests::default();
        let first = guests
            .registry
            .lock()
            .unwrap()
            .acquire("main", Some(vec![1]))
            .unwrap();
        assert!(!guests.owns("main", &first.lease));
        assert!(guests
            .attach("other", &first.lease, &first.partition)
            .is_err());
        assert!(guests.attach("main", &first.lease, "unrelated").is_err());
        guests
            .attach("main", &first.lease, &first.partition)
            .unwrap();
        assert!(guests.owns("main", &first.lease));
        assert!(!guests.owns("other", &first.lease));
        assert!(guests
            .attach("main", &first.lease, &first.partition)
            .is_err());
        let expired = guests.registry.lock().unwrap().release_owner("main");
        assert_eq!(expired, [first.lease.clone()]);
        assert!(!guests.owns("main", &first.lease));
        assert!(guests
            .attach("main", &first.lease, &first.partition)
            .is_err());
    }

    #[test]
    fn workspace_lengths_use_javascript_code_units() {
        let mut registry = Registry::default();
        for key in [None, Some(vec![]), Some(vec![0; MAX_WORKSPACE_UNITS + 1])] {
            assert!(registry.acquire("main", key).is_err());
        }
        assert!(registry
            .acquire("main", Some(vec![0xd800; MAX_WORKSPACE_UNITS]))
            .is_ok());
        assert!(registry.release("main", None).is_err());
        assert!(registry.release("main", Some(vec![0xd800])).is_ok());
    }
    #[test]
    fn reservation_trace_matches_the_original_on_windows() {
        if !cfg!(windows) {
            return;
        }
        use serde_json::{json, Value};
        use std::process::Command;

        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap();
        let run = Command::new("node")
            .arg("tools/reference-browser-guests.mjs")
            .current_dir(root)
            .output()
            .expect("run the pinned guest registry");
        assert!(
            run.status.success(),
            "{}",
            String::from_utf8_lossy(&run.stderr)
        );
        let reference: Value = serde_json::from_slice(&run.stdout).unwrap();
        let mut registry = Registry::default();
        let mut leases: Vec<String> = Vec::new();
        let mut partitions: Vec<String> = Vec::new();
        let mut actual = Vec::new();
        for operation in reference["operations"].as_array().unwrap() {
            let owner = operation.get(1).map(Value::to_string).unwrap_or_default();
            let result = match operation[0].as_str().unwrap() {
                "acquire" => {
                    let workspace = serde_json::from_value(operation[2].clone()).unwrap();
                    registry.acquire(&owner, workspace).map(|reserved| {
                        assert!(!leases.contains(&reserved.lease));
                        leases.push(reserved.lease);
                        let index = partitions
                            .iter()
                            .position(|part| *part == reserved.partition)
                            .unwrap_or_else(|| {
                                partitions.push(reserved.partition);
                                partitions.len() - 1
                            });
                        json!({"partition": index})
                    })
                }
                "release" => {
                    let id = &leases[operation[2].as_u64().unwrap() as usize];
                    registry
                        .release(&owner, Some(id.encode_utf16().collect()))
                        .map(|()| Value::Null)
                }
                action @ ("cleanup" | "inPage" | "subframe" | "rendererGone" | "destroyed") => {
                    let event = match action {
                        "rendererGone" => GuestOwnerEvent::RendererGone,
                        "destroyed" => GuestOwnerEvent::Destroyed,
                        _ => GuestOwnerEvent::Navigation { main_frame: action != "subframe", in_place: action == "inPage" },
                    };
                    if event.ends_leases() { registry.release_owner(&owner); }
                    Ok(Value::Null)
                }
                "restart" => {
                    registry = Registry::default();
                    Ok(Value::Null)
                }
                other => panic!("unexpected trace operation: {other}"),
            };
            actual.push(result.unwrap_or_else(|error| json!({"error": error})));
        }
        assert_eq!(Value::Array(actual), reference["expected"]);
    }
}
