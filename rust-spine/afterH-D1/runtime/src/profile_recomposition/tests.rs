use super::*;
use serde_json::json;

struct Fixture {
    moved: bool,
    required: bool,
    log: Vec<String>,
}

fn patch(value: Value) -> Patch {
    value.as_object().unwrap().clone()
}

fn row(token: u64, id: &str, tree: u64, parent: Option<&str>, index: isize) -> Entry {
    Entry {
        token,
        id: id.into(),
        tree: Some(tree),
        parent_id: parent.map(str::to_owned),
        group: 1,
        index,
        options: json!({"id": id}),
        parent_has_uid: true,
        enabled: true,
        fiber: Some(Fiber {
            token: token + 10,
            has_uid: true,
            state: 1,
        }),
    }
}

impl Loader for Fixture {
    fn root_token(&self) -> Option<u64> {
        Some(0)
    }

    fn root_snapshot(&self, token: u64) -> Result<Root, String> {
        Ok(Root {
            token,
            tree: Some(1),
            patches: vec![patch(json!({"insert":[
                {"id":"group","name":"cordis:group","config":[{"id":"child"}]},
                {"id":"older"}
            ]}))],
        })
    }

    fn entries(&self) -> Vec<Entry> {
        vec![
            row(1, "group", 1, None, 2),
            row(2, "child", 1, Some("group"), 0),
            row(3, "older", 1, None, 0),
            row(4, "child", 2, None, 0),
        ]
    }

    fn parent_data(&self, _: u64) -> Option<u64> {
        Some(1)
    }
    fn fiber(&self, token: u64) -> Option<Fiber> {
        self.entries()
            .into_iter()
            .find(|row| row.token == token)
            .and_then(|row| row.fiber)
    }

    async fn inactive(&mut self, after: bool) -> Result<Vec<Inactive>, String> {
        self.log
            .push(if after { "audit" } else { "snapshot" }.into());
        if self.moved {
            return Ok(vec![]);
        }
        let mut failures = vec![Inactive {
            id: "unavailable".into(),
            entry: Some(5),
            fiber: None,
            options: json!({"id":"unavailable"}),
            diagnostic: if after {
                "unavailable: import error"
            } else {
                "unavailable: not imported"
            }
            .into(),
            pending: false,
        }];
        if after && self.required {
            failures.push(Inactive {
                id: "target".into(),
                entry: Some(6),
                fiber: None,
                options: json!({"id":"target"}),
                diagnostic: "target: pending provider".into(),
                pending: true,
            });
        }
        Ok(failures)
    }
    async fn compute_latest_resolution(&mut self) -> Result<Option<Value>, String> {
        self.log.push("compute".into());
        Ok(Some(json!({"localPackageNames":["new"]})))
    }
    fn resolution(&self) -> Option<&Value> {
        None
    }
    fn publish_resolution(&mut self, _: Value) -> Result<Publication, String> {
        self.log.push("publish".into());
        Ok(if self.moved {
            Publication::RequiresRestart
        } else {
            Publication::Published
        })
    }
    fn stop_row(&mut self, entry: u64) {
        self.log.push(format!("stop:{entry}"));
    }
    async fn settle_fibers(&mut self, fibers: &[u64]) {
        self.log.push(format!("fibers:{fibers:?}"));
    }
    async fn settle(&mut self) -> Result<(), String> {
        self.log.push("settle".into());
        Ok(())
    }
    fn prepare(&mut self, _: &Root, patches: &[Patch], _: &str) -> Result<Vec<Patch>, String> {
        self.log.push("prepare".into());
        Ok(patches.to_vec())
    }
    async fn update_include(&mut self, _: &Root, _: Vec<Patch>) -> Result<(), String> {
        self.log.push("apply".into());
        Ok(())
    }
    async fn resume_entry(&mut self, _: u64) -> Result<(), String> {
        Ok(())
    }
    async fn restore_row(&mut self, _: u64, index: isize, options: Value) -> Result<(), String> {
        self.log.push(format!(
            "restore:{index}:{}",
            options["id"].as_str().unwrap()
        ));
        Ok(())
    }
    fn emit(&mut self, event: &'static str) {
        self.log.push(event.into());
    }
    fn warn(&mut self, message: &str) {
        self.log.push(format!("warn:{message}"));
    }
}

#[tokio::test(flavor = "current_thread")]
#[cfg_attr(not(windows), ignore = "Windows profile lifecycle comparison")]
async fn moved_packages_restore_topmost_rows_after_waiting_for_all_removed_fibers() {
    let mut fixture = Fixture {
        moved: true,
        required: false,
        log: vec![],
    };
    let outcome = recompose(&mut fixture, &[], "dsh", &[], &[]).await.unwrap();
    assert_eq!(outcome.restart_reason, Some("package-moved"));
    assert_eq!(
        fixture.log,
        [
            "snapshot",
            "compute",
            "stop:1",
            "stop:3",
            "fibers:[11, 12, 13]",
            "settle",
            "publish",
            "restore:0:older",
            "restore:2:group",
            "settle",
            "audit",
        ]
    );
}

#[tokio::test(flavor = "current_thread")]
#[cfg_attr(not(windows), ignore = "Windows profile lifecycle comparison")]
async fn an_old_import_failure_stays_a_warning_but_a_required_pending_target_rejects() {
    let mut fixture = Fixture {
        moved: false,
        required: false,
        log: vec![],
    };
    assert_eq!(
        reconcile_patches(&mut fixture, &[], "dsh", &[])
            .await
            .unwrap(),
        ["unavailable: import error"]
    );
    assert_eq!(
        fixture.log,
        [
            "snapshot",
            "prepare",
            "apply",
            "settle",
            "fibers:[11, 12, 13, 14]",
            "settle",
            "audit",
            "app-boot/config-reload"
        ]
    );
    fixture.required = true;
    fixture.log.clear();
    let error = reconcile_patches(&mut fixture, &[], "dsh", &["target"])
        .await
        .unwrap_err();
    assert_eq!(
        error,
        "dsh: warning: 1 entry did not activate\ntarget: pending provider"
    );
    assert_eq!(fixture.log.last().unwrap(), "audit");
}

#[test]
#[cfg_attr(
    not(windows),
    ignore = "Windows native Include reconfiguration comparison"
)]
fn mounted_editor_compares_rejected_rows_across_update_and_rollback() {
    use crate::wire::WireText;
    let home = tempfile::tempdir().unwrap();
    let file = json!({"id":"file-row","name":"fixture-file"});
    let invalid = |field: Value| {
        patch(json!({"insert":[{"id":"bad","name":"fixture-invalid","inject":field}]}))
    };
    let first = invalid(json!(false));
    let mut initial = Tree::compose(std::iter::once(&first)).unwrap();
    initial.mount_root(vec![file]).unwrap();
    crate::startup_entry_audit::audit(&mut initial, WireText::from("cordis.yml")).unwrap();
    let mut root = initial.editor_root;
    let generation = |root: &mut EditorRoot, patch: &Patch, required: &[&str]| {
        let (tree, error) = root
            .update(home.path(), std::slice::from_ref(patch), required)
            .unwrap();
        assert!(tree.has_service("fixture-file").unwrap());
        assert!(!tree.has_service("fixture-invalid").unwrap());
        error
    };
    assert!(generation(&mut root, &first, &[]).is_none());
    let changed = invalid(json!([false]));
    assert!(generation(&mut root, &changed, &[])
        .unwrap()
        .contains("inject.0 must be a string"));
    assert!(generation(&mut root, &changed, &[]).is_none());
    assert!(generation(&mut root, &changed, &["bad"]).is_some());
    assert!(generation(&mut root, &first, &[])
        .unwrap()
        .contains("inject must be"));
    assert!(generation(&mut root, &first, &[]).is_none());
}
