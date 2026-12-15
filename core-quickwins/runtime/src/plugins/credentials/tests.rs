//! Cases from packages/credentials/credentials/tests and
//! credentials-local/tests (local.spec.ts, records.spec.ts,
//! migration.spec.ts). Document texts after each write are the ones the
//! specs assert, or were recorded from the original `renderRef` /
//! `renderRecord` with yaml 2.9.0 under Node.
use super::local::{mask_credential, parse_credentials_document, render_record, render_ref, LocalCredentialsPlugin};
use super::*;
use crate::plugin_host::context::Scope;
use crate::plugin_host::{FiberState, Root, RootFacts};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

const KEY: &str = "DSH_CRED_TEST";
const OTHER: &str = "DSH_CRED_OTHER";

fn scratch() -> PathBuf {
    let base = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target"))
        .join("credentials-tests");
    std::fs::create_dir_all(&base).unwrap();
    base
}

fn block<T>(future: impl std::future::Future<Output = T>) -> T {
    tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(future)
}

fn write_doc(path: &std::path::Path, text: &str) {
    std::fs::write(path, text).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)).unwrap();
    }
}

struct Booted {
    ctx: Context,
    _dir: tempfile::TempDir,
    path: PathBuf,
    seen: Arc<Mutex<Vec<String>>>,
    records: Arc<Mutex<Vec<String>>>,
}

impl Booted {
    fn credentials(&self) -> Arc<Credentials> {
        self.ctx.get::<Credentials>("credentials").unwrap()
    }
    fn text(&self) -> String {
        std::fs::read_to_string(&self.path).unwrap()
    }
}

fn boot_with(initial: Option<&str>, env: &[(&str, &str)]) -> Result<Booted, String> {
    let dir = tempfile::Builder::new().prefix("cred-").tempdir_in(scratch()).unwrap();
    let path = dir.path().join(".credentials.yaml");
    if let Some(text) = initial {
        write_doc(&path, text);
    }
    let ctx = Root::new(RootFacts {
        home: dir.path().to_path_buf(),
        cwd: dir.path().to_string_lossy().into_owned(),
        env: HashMap::new(),
        platform: "linux",
        resolve_package: Box::new(|_| None),
    });
    let layers = vec![crate::launch_environment::Layer {
        source: Source::Process,
        path: None,
        values: env.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect(),
    }];
    ctx.provide(CONTEXT_KEY, Arc::new(Snapshot::from_layers(layers, false)), None).unwrap();
    let seen: Arc<Mutex<Vec<String>>> = Arc::default();
    let records: Arc<Mutex<Vec<String>>> = Arc::default();
    {
        let seen = seen.clone();
        ctx.on::<ReferenceUpdated>(Arc::new(move |r: &str| seen.lock().unwrap().push(r.to_owned()))).unwrap();
        let records = records.clone();
        ctx.on::<RecordUpdated>(Arc::new(move |k: &str| records.lock().unwrap().push(k.to_owned()))).unwrap();
    }
    let fiber = ctx
        .plugin(Arc::new(LocalCredentialsPlugin), json!({"path": path.to_string_lossy(), "watch": false}), Scope::default())
        .unwrap();
    if fiber.state() != FiberState::Active {
        return Err(fiber.error().unwrap_or_default());
    }
    Ok(Booted { ctx, _dir: dir, path, seen, records })
}

fn boot(initial: Option<&str>) -> Booted {
    boot_with(initial, &[]).unwrap()
}

// ------------------------------------------------------------- the seam

#[test]
fn credential_refs_and_keys_follow_their_grammars() {
    for valid in ["DEEPSEEK_API_KEY", "_private", "lower_case9"] {
        assert_eq!(credential_ref(valid).unwrap(), valid);
    }
    for invalid in ["", "9LEADING", "WITH-DASH", "WITH SPACE", "ns:key"] {
        assert!(credential_ref(invalid).is_err(), "{invalid}");
    }
    assert_eq!(credential_ref("a-b").unwrap_err(), "credential ref \"a-b\" must match /^[A-Za-z_][A-Za-z0-9_]*$/");
    for valid in ["llm-pi-ai", "openai-codex", "a", "z9"] {
        assert!(is_credential_key_segment(valid));
    }
    for invalid in ["", "My_Proxy", "z.ai", "UPPER", "9leading", "a/b"] {
        assert!(!is_credential_key_segment(invalid), "{invalid}");
    }
    assert_eq!(parse_credential_key("llm-pi-ai/codex").unwrap(), "llm-pi-ai/codex");
    assert_eq!(parse_credential_key("codex").unwrap_err(), "credential key \"codex\" must be \"<scope>/<id>\"");
    assert_eq!(credential_key_scope("llm-pi-ai/codex"), "llm-pi-ai");
    assert_eq!(credential_key_id("llm-pi-ai/codex"), "codex");
}

#[test]
fn api_keys_are_trimmed_printable_ascii() {
    assert_eq!(normalize_api_key("sk-0123456789abcdef"), ApiKeyCheck::Ok("sk-0123456789abcdef".into()));
    assert_eq!(normalize_api_key("  sk-abc\t\n"), ApiKeyCheck::Ok("sk-abc".into()));
    for raw in ["", "   ", "\t"] {
        assert_eq!(normalize_api_key(raw), ApiKeyCheck::Rejected("empty"));
    }
    for raw in ["sk-\u{1F600}abc", "sk-你好", "sk-abc，", "sk-abc def", "sk-abc\x01", "sk-café"] {
        assert_eq!(normalize_api_key(raw), ApiKeyCheck::Rejected("illegalCharacters"), "{raw}");
    }
    assert_eq!(normalize_api_key("!~"), ApiKeyCheck::Ok("!~".into()));
}

#[test]
fn reference_reads_fall_back_to_the_launch_environment_only_without_a_service() {
    for value in [None, Some(""), Some("ambient-key")] {
        let ctx = Root::new(RootFacts {
            home: scratch(),
            cwd: String::new(),
            env: HashMap::new(),
            platform: "linux",
            resolve_package: Box::new(|_| None),
        });
        let values = value.map(|v| vec![("TEST_PROVIDER_KEY".to_owned(), v.to_owned())]).unwrap_or_default();
        let layers = vec![crate::launch_environment::Layer { source: Source::Process, path: None, values }];
        ctx.provide(CONTEXT_KEY, Arc::new(Snapshot::from_layers(layers, false)), None).unwrap();
        let expected = value.filter(|v| !v.is_empty()).map(str::to_owned);
        assert_eq!(block(resolve_credential_ref(&ctx, "TEST_PROVIDER_KEY")).unwrap(), expected);
        assert_eq!(block(credential_ref_configured(&ctx, "TEST_PROVIDER_KEY")).unwrap(), expected.is_some());
    }
}

// ------------------------------------------------------- credentials-local

#[test]
fn the_managed_file_wins_and_unset_reveals_the_environment() {
    let h = boot_with(Some("version: 1\nrefs:\n  DSH_CRED_TEST: from-file\n"), &[(KEY, "from-launch"), (OTHER, "ambient")]).unwrap();
    let c = h.credentials();
    assert_eq!(block(c.resolve(KEY)).unwrap(), Some(ResolvedCredential { value: "from-file".into(), source: "file".into() }));
    assert_eq!(block(c.describe(KEY)).unwrap().to_json(), json!({"configured": true, "source": "file", "writable": true, "masked": "•".repeat(9)}));
    assert_eq!(block(c.describe(OTHER)).unwrap().to_json(), json!({"configured": true, "source": "env", "writable": true}));
    block(c.unset(KEY)).unwrap();
    assert_eq!(block(c.resolve(KEY)).unwrap(), Some(ResolvedCredential { value: "from-launch".into(), source: "env".into() }));
    assert_eq!(block(c.describe("NOPE")).unwrap().to_json(), json!({"configured": false, "writable": true}));
    assert_eq!(*h.seen.lock().unwrap(), [KEY]);
}

#[test]
fn writes_patch_one_entry_as_the_spec_records() {
    let h = boot(None);
    let c = h.credentials();
    block(c.set(KEY, "sk-fresh")).unwrap();
    assert_eq!(h.text(), "version: 1\nrefs:\n  DSH_CRED_TEST: sk-fresh\n");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(&h.path).unwrap().permissions().mode() & 0o777, 0o600);
    }
    assert_eq!(*h.seen.lock().unwrap(), [KEY]);
    assert_eq!(block(c.set(KEY, "")).unwrap_err(), "credentials-local: an empty value cannot be stored for \"DSH_CRED_TEST\"; use unset");

    let h = boot(Some("version: 1\nrefs:\n  # deployment notes\n  DSH_CRED_OTHER: keep\n\n  # the one under edit\n  DSH_CRED_TEST: old\n"));
    block(h.credentials().set(KEY, "new value!")).unwrap();
    assert_eq!(h.text(), "version: 1\nrefs:\n  # deployment notes\n  DSH_CRED_OTHER: keep\n\n  # the one under edit\n  DSH_CRED_TEST: new value!\n");

    let h = boot(Some("version: 1\nrefs:\n  # about the doomed one\n  DSH_CRED_TEST: gone\n  # about the survivor\n  DSH_CRED_OTHER: stays\n"));
    block(h.credentials().unset(KEY)).unwrap();
    assert_eq!(h.text(), "version: 1\nrefs:\n  # about the survivor\n  DSH_CRED_OTHER: stays\n");
    block(h.credentials().unset(KEY)).unwrap();
    assert_eq!(*h.seen.lock().unwrap(), [KEY]);

    let h = boot(Some("version: 1\nrefs:\n  DSH_CRED_TEST: only\n"));
    block(h.credentials().unset(KEY)).unwrap();
    assert_eq!(h.text(), "version: 1\nrefs: {}\n");
}

#[test]
fn values_round_trip_and_mask_by_code_points() {
    let h = boot(None);
    let c = h.credentials();
    block(c.set(KEY, "line one\nline two")).unwrap();
    block(c.set(OTHER, "both ' and \"")).unwrap();
    drop(c);
    let reread = boot(Some(&h.text()));
    let c = reread.credentials();
    assert_eq!(block(c.resolve(KEY)).unwrap().unwrap().value, "line one\nline two");
    assert_eq!(block(c.resolve(OTHER)).unwrap().unwrap().value, "both ' and \"");
    assert_eq!(block(c.describe(KEY)).unwrap().masked.unwrap(), format!("line {} two", "•".repeat(8)));
    // 23 characters: the provider prefix and five more, 11 hidden, the last four.
    assert_eq!(mask_credential("sk-abcdefghijklmnop1234"), format!("sk-abcde{}1234", "•".repeat(11)));
    assert_eq!(mask_credential("short-key"), "•".repeat(9));
}

/// Texts recorded from the original renderRef/renderRecord (yaml 2.9.0).
#[test]
fn rendering_matches_the_recorded_documents() {
    let base = "# credentials\nversion: 1\nrefs:\n  # first note\n  A: old\n  B: b # tail\nother: 2\n";
    assert_eq!(render_ref(None, "A", Some("v")).unwrap(), "version: 1\nrefs:\n  A: v\n");
    let quoted = [
        ("sk-abc:def", "sk-abc:def"), ("#x", "\"#x\""), ("yes", "yes"), ("123", "\"123\""), ("a b", "a b"),
        (" lead", "\" lead\""), ("x\"y", "x\"y"), ("it's", "it's"), ("line\nbreak", "|-\n    line\n    break"),
        ("null", "\"null\""), ("~", "\"~\""), ("-x", "-x"), ("é", "é"),
    ];
    for (value, spelled) in quoted {
        assert_eq!(render_ref(None, "K", Some(value)).unwrap(), format!("version: 1\nrefs:\n  K: {spelled}\n"), "{value:?}");
    }
    assert_eq!(render_ref(Some(base), "A", Some("new")).unwrap(), base.replace("A: old", "A: new"));
    assert_eq!(render_ref(Some(base), "A", None).unwrap(), "# credentials\nversion: 1\nrefs:\n  B: b # tail\nother: 2\n");
    assert_eq!(render_ref(Some(base), "B", None).unwrap(), "# credentials\nversion: 1\nrefs:\n  # first note\n  A: old\nother: 2\n");
    assert_eq!(render_ref(Some(base), "C", Some("c")).unwrap(), base.replace("B: b # tail\n", "B: b # tail\n  C: c\n"));
    assert_eq!(render_ref(Some("refs:\n  A: a\n"), "B", Some("b")).unwrap(), "refs:\n  A: a\n  B: b\nversion: 1\n");
    assert_eq!(render_ref(Some("# only a comment\n"), "A", Some("v")).unwrap(), "# only a comment\n\nversion: 1\nrefs:\n  A: v\n");
    let api = CredentialRecord::ApiKey { key: Some("k".into()), env: Some([("X".to_owned(), "1".to_owned())].into()) };
    assert_eq!(
        render_record(None, "llm-x/openai", Some(&api)).unwrap(),
        "version: 1\nrecords:\n  llm-x/openai:\n    kind: api-key\n    key: k\n    env:\n      X: \"1\"\n"
    );
    let grant = CredentialRecord::Grant {
        payload: json!({"token": "t", "n": 1, "f": 1.5, "ok": true, "z": null, "nested": {"a": [1, "two", {"b": []}], "e": {}}}),
    };
    assert_eq!(
        render_record(Some(base), "mcp-client/srv", Some(&grant)).unwrap(),
        format!("{base}records:\n  mcp-client/srv:\n    kind: grant\n    payload:\n      token: t\n      n: 1\n      f: 1.5\n      ok: true\n      z: null\n      nested:\n        a:\n          - 1\n          - two\n          - b: []\n        e: {{}}\n")
    );
    assert_eq!(
        render_record(Some("version: 1\nrecords:\n  # r\n  a-b/c: { kind: grant, payload: 1 }\n  d-e/f:\n    kind: api-key\n"), "a-b/c", None).unwrap(),
        "version: 1\nrecords:\n  d-e/f:\n    kind: api-key\n"
    );
}

#[test]
fn records_modify_under_the_lock_and_emit_their_key() {
    let h = boot(None);
    let c = h.credentials();
    let key = "mcp-client/srv";
    let stored = block(c.modify_record(
        key,
        Box::new(|current| {
            Box::pin(async move {
                assert_eq!(current, None);
                Ok(Some(CredentialRecord::Grant { payload: json!({"token": "t"}) }))
            })
        }),
    ))
    .unwrap();
    assert_eq!(stored, Some(CredentialRecord::Grant { payload: json!({"token": "t"}) }));
    assert_eq!(block(c.describe_record(key)).unwrap(), CredentialRecordInfo { configured: true, kind: Some("grant"), writable: true });
    assert_eq!(block(c.list_records()).unwrap(), [CredentialRecordEntry { key: key.into(), kind: "grant" }]);
    let declined = block(c.modify_record(key, Box::new(|_| Box::pin(async { Ok(None) })))).unwrap();
    assert_eq!(declined, Some(CredentialRecord::Grant { payload: json!({"token": "t"}) }));
    let refused = block(c.modify_record(
        "llm-x/acme",
        Box::new(|_| Box::pin(async { Ok(Some(CredentialRecord::ApiKey { key: Some(String::new()), env: None })) })),
    ));
    assert_eq!(refused.unwrap_err(), "credentials-local: record \"llm-x/acme\" has an empty key; omit the field instead");
    block(c.delete_record(key)).unwrap();
    block(c.delete_record(key)).unwrap();
    assert_eq!(block(c.read_record(key)).unwrap(), None);
    assert_eq!(*h.records.lock().unwrap(), [key, key]);
    assert_eq!(h.text(), "version: 1\nrecords: {}\n");
}

#[test]
fn boot_refuses_documents_it_cannot_trust() {
    let cases: &[(&str, &str)] = &[
        ("DSH_CRED_TEST: [nope]\n", "nest the existing 1 entry under"),
        ("DSH_CRED_TEST: a\nDSH_CRED_OTHER: [b]\n", "nest the existing 2 entries under"),
        ("DSH_CRED_TEST: \"\"\n", "pre-release flat layout"),
        ("not-a-ref: value\n", "pre-release flat layout"),
        ("%YAML 1.2\n---\nDSH_CRED_TEST: a\n", "pre-release flat layout"),
        ("version: 2\nrefs: {}\n", "declares version 2; this build reads version 1"),
        ("version: 1\nrefs: nope\n", "\"refs\" in "),
        ("version: 1\nrefs:\n  not-a-ref: value\n", "credential ref \"not-a-ref\""),
        ("version: 1\nrefs:\n  DSH_CRED_TEST: 123\n", "must be a string"),
        ("version: 1\nrefs:\n  DSH_CRED_TEST: \"\"\n", "is empty; remove the key instead"),
        ("version: 1\nrecords:\n  codex:\n    kind: grant\n    payload: 1\n", "must be \"<scope>/<id>\""),
        ("version: 1\nrecords:\n  llm-pi-ai/codex: token\n", "record \"llm-pi-ai/codex\" in "),
        ("version: 1\nrecords:\n  llm-pi-ai/codex:\n    payload: 1\n", "has no kind"),
        ("version: 1\nrecords:\n  llm-pi-ai/codex:\n    kind: token\n", "unknown kind \"token\""),
        ("version: 1\nrecords:\n  llm-pi-ai/codex:\n    kind: grant\n    payload: 1\n    extra: 2\n", "unknown field \"extra\""),
        ("version: 1\nrecords:\n  llm-pi-ai/codex:\n    kind: grant\n", "has no payload"),
        ("version: 1\nrecords:\n  llm-pi-ai/acme:\n    kind: api-key\n    key: \"\"\n", "non-string or empty key"),
        ("version: 1\nrecords:\n  llm-pi-ai/acme:\n    kind: api-key\n    env: nope\n", "non-mapping env"),
        ("version: 1\nrecords:\n  llm-pi-ai/acme:\n    kind: api-key\n    env:\n      AWS_PROFILE: \"\"\n", "env \"AWS_PROFILE\" in "),
        ("DSH_CRED_TEST: \"unterminated\n", "invalid document"),
    ];
    for (text, message) in cases {
        let error = boot_with(Some(text), &[]).err().unwrap_or_else(|| panic!("booted: {text:?}"));
        assert!(error.contains(message), "{text:?}: {error}");
    }
    let secret = "sk-live-DO-NOT-LOG-abcdef123456";
    let error = parse_credentials_document(&format!("version: 1\n{secret}: [\n"), "/f").unwrap_err();
    assert!(!error.contains(secret), "{error}");
}

#[test]
fn the_flat_layout_migrates_in_place_and_unknown_keys_survive_writes() {
    let h = boot(Some("# mine\nDSH_CRED_TEST: a\n"));
    assert_eq!(h.text(), "version: 1\nrefs:\n  # mine\n  DSH_CRED_TEST: a\n");
    assert_eq!(block(h.credentials().resolve(KEY)).unwrap().unwrap().value, "a");

    let h = boot(Some("version: 1\nGITLAB_TOKEN: glpat-secret\nACCOUNT_ID: 9007199254740993\nrefs:\n  DSH_CRED_TEST: sk-file\n"));
    assert_eq!(block(h.credentials().resolve("GITLAB_TOKEN")).unwrap(), None);
    block(h.credentials().set(OTHER, "sk-other")).unwrap();
    assert_eq!(
        h.text(),
        "version: 1\nGITLAB_TOKEN: glpat-secret\nACCOUNT_ID: 9007199254740993\nrefs:\n  DSH_CRED_TEST: sk-file\n  DSH_CRED_OTHER: sk-other\n"
    );
}

#[cfg(unix)]
#[test]
fn a_document_readable_beyond_its_owner_fails_boot() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::Builder::new().prefix("cred-").tempdir_in(scratch()).unwrap();
    let path = dir.path().join(".credentials.yaml");
    std::fs::write(&path, "version: 1\n").unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
    let ctx = Root::new(RootFacts {
        home: dir.path().to_path_buf(),
        cwd: String::new(),
        env: HashMap::new(),
        platform: "linux",
        resolve_package: Box::new(|_| None),
    });
    let fiber = ctx
        .plugin(Arc::new(LocalCredentialsPlugin), json!({"path": path.to_string_lossy(), "watch": false}), Scope::default())
        .unwrap();
    let error = fiber.error().unwrap();
    assert!(error.contains("is readable beyond its owner (mode 644)"), "{error}");
}

/// The watcher publishes an external edit as a reference update.
#[test]
fn external_edits_hot_publish() {
    let dir = tempfile::Builder::new().prefix("cred-").tempdir_in(scratch()).unwrap();
    let path = dir.path().join(".credentials.yaml");
    write_doc(&path, "version: 1\nrefs:\n  DSH_CRED_TEST: one\n");
    let ctx = Root::new(RootFacts {
        home: dir.path().to_path_buf(),
        cwd: String::new(),
        env: HashMap::new(),
        platform: "linux",
        resolve_package: Box::new(|_| None),
    });
    let seen: Arc<Mutex<Vec<String>>> = Arc::default();
    let sink = seen.clone();
    ctx.on::<ReferenceUpdated>(Arc::new(move |r: &str| sink.lock().unwrap().push(r.to_owned()))).unwrap();
    let fiber = ctx
        .plugin(Arc::new(LocalCredentialsPlugin), json!({"path": path.to_string_lossy(), "debounceMs": 20}), Scope::default())
        .unwrap();
    assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
    std::thread::sleep(std::time::Duration::from_millis(100));
    write_doc(&path, "version: 1\nrefs:\n  DSH_CRED_TEST: two\n  DSH_CRED_OTHER: new\n");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while seen.lock().unwrap().len() < 2 {
        assert!(std::time::Instant::now() < deadline, "{:?}", seen.lock().unwrap());
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let credentials = ctx.get::<Credentials>("credentials").unwrap();
    assert_eq!(block(credentials.resolve(KEY)).unwrap().unwrap().value, "two");
    assert_eq!(*seen.lock().unwrap(), [KEY, OTHER]);
    fiber.stop(&ctx);
}

/// Codex mcp1: trailing newlines survive a write. Texts recorded from yaml
/// 2.9.0 (trace/yamlnl.mjs, trace/yamlq.mjs).
#[test]
fn newline_and_control_values_render_as_recorded() {
    let cases = [
        ("key\n", "|\n    key"),
        ("key\n\n", "|+\n    key\n"),
        ("key\n\n\n", "|+\n    key\n\n"),
        ("a\n\nb", "|-\n    a\n\n    b"),
        ("a\nb\n", "|\n    a\n    b"),
        ("\n", "|+\n    "),
        ("\n\n", "|+\n    \n"),
        ("\nx", "|-\n    \n    x"),
        ("  lead\nx", "|2-\n      lead\n    x"),
        ("a\n  b", "|-\n    a\n      b"),
        ("a \nb", "|-\n    a \n    b"),
        ("a\tb\nc", "|-\n    a\tb\n    c"),
        ("a\r\nb", "\"a\\r\\nb\""),
        ("x\n ", "\"x\\n \""),
        ("a\n\nb\n\n", "|+\n    a\n\n    b\n"),
        ("a\u{1}b", "\"a\\x01b\""),
        ("a\u{1b}b\nc", "\"a\\eb\\nc\""),
    ];
    for (value, spelled) in cases {
        assert_eq!(render_ref(None, "K", Some(value)).unwrap(), format!("version: 1\nrefs:\n  K: {spelled}\n"), "{value:?}");
    }
    let h = boot(None);
    let c = h.credentials();
    block(c.set(KEY, "key\n")).unwrap();
    block(c.set(OTHER, "key\n\n")).unwrap();
    drop(c);
    let reread = boot(Some(&h.text()));
    let c = reread.credentials();
    assert_eq!(block(c.resolve(KEY)).unwrap().unwrap().value, "key\n");
    assert_eq!(block(c.resolve(OTHER)).unwrap().unwrap().value, "key\n\n");
}

/// Codex mcp1: a same-size rewrite that keeps the modification time is
/// still seen, and disposal does not wait out a long debounce.
#[test]
fn same_size_edits_publish_and_close_is_prompt() {
    let dir = tempfile::Builder::new().prefix("cred-").tempdir_in(scratch()).unwrap();
    let path = dir.path().join(".credentials.yaml");
    write_doc(&path, "version: 1\nrefs:\n  DSH_CRED_TEST: one\n");
    let ctx = Root::new(RootFacts {
        home: dir.path().to_path_buf(),
        cwd: String::new(),
        env: HashMap::new(),
        platform: "linux",
        resolve_package: Box::new(|_| None),
    });
    let fiber = ctx
        .plugin(Arc::new(LocalCredentialsPlugin), json!({"path": path.to_string_lossy(), "debounceMs": 20}), Scope::default())
        .unwrap();
    assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
    std::thread::sleep(std::time::Duration::from_millis(100));
    // One atomic replacement with the same size and modification time, so
    // the watcher never sees an intermediate stamp: only the content differs.
    let modified = std::fs::metadata(&path).unwrap().modified().unwrap();
    let staged = dir.path().join(".credentials.yaml.next");
    write_doc(&staged, "version: 1\nrefs:\n  DSH_CRED_TEST: two\n");
    std::fs::File::options().write(true).open(&staged).unwrap().set_modified(modified).unwrap();
    std::fs::rename(&staged, &path).unwrap();
    let credentials = ctx.get::<Credentials>("credentials").unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while block(credentials.resolve(KEY)).unwrap().unwrap().value != "two" {
        assert!(std::time::Instant::now() < deadline, "the same-size edit was not seen");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    fiber.stop(&ctx);

    let slow = ctx
        .plugin(Arc::new(LocalCredentialsPlugin), json!({"path": path.to_string_lossy(), "debounceMs": 60000}), Scope::default())
        .unwrap();
    assert_eq!(slow.state(), FiberState::Active, "{:?}", slow.error());
    std::thread::sleep(std::time::Duration::from_millis(100));
    write_doc(&path, "version: 1\nrefs:\n  DSH_CRED_TEST: three\n");
    std::thread::sleep(std::time::Duration::from_millis(400));
    let started = std::time::Instant::now();
    slow.stop(&ctx);
    assert!(started.elapsed() < std::time::Duration::from_secs(5), "close waited {:?}", started.elapsed());
}

/// Codex mcp2: quoting reads JSON escapes in order (an escaped backslash
/// before `u` is no `\uXXXX`) and prefers single quotes for a value with
/// `"` and no `'`. Recorded from yaml 2.9.0 (trace/yamlq2.mjs).
#[test]
fn backslash_u_values_quote_as_recorded() {
    let cases = [
        (r##"#\u"##, r##""#\\u""##),
        (r##"#a\u0000b"##, r##""#a\\u0000b""##),
        ("\\\\u0001\u{1}", r##""\\\\u0001\x01""##),
        (r##"#\"x"##, r##"'#\"x'"##),
        (r##""\u2028""##, r##"'"\u2028"'"##),
    ];
    for (value, spelled) in cases {
        assert_eq!(render_ref(None, "K", Some(value)).unwrap(), format!("version: 1\nrefs:\n  K: {spelled}\n"), "{value:?}");
    }
    let h = boot(None);
    let c = h.credentials();
    block(c.set(KEY, r##"#\u"##)).unwrap();
    block(c.set(OTHER, r##"#a\u0000b"##)).unwrap();
    drop(c);
    let reread = boot(Some(&h.text()));
    let c = reread.credentials();
    assert_eq!(block(c.resolve(KEY)).unwrap().unwrap().value, r##"#\u"##);
    assert_eq!(block(c.resolve(OTHER)).unwrap().unwrap().value, r##"#a\u0000b"##);
}

/// gpui2b finding (thread policy): with a host mailbox, the worker's change
/// notifications (a write's and an external edit's) reach the listeners on
/// the host thread, never on `dsh-credentials-local`
/// (`Context::listeners` asserts the runtime thread).
#[test]
fn change_notifications_run_on_the_host_thread() {
    let dir = tempfile::Builder::new().prefix("cred-").tempdir_in(scratch()).unwrap();
    let path = dir.path().join(".credentials.yaml");
    write_doc(&path, "version: 1\nrefs:\n  DSH_CRED_TEST: one\n");
    let ctx = Root::new(RootFacts {
        home: dir.path().to_path_buf(),
        cwd: String::new(),
        env: HashMap::new(),
        platform: "linux",
        resolve_package: Box::new(|_| None),
    });
    let (mailbox, lane) = crate::mailbox::mailbox("test-host");
    let host_thread = std::thread::Builder::new()
        .name("test-host".into())
        .spawn(move || {
            crate::host_thread::enter();
            let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
            tokio::task::LocalSet::new().block_on(&runtime, lane.run(crate::mailbox::HostCx::new(None)));
        })
        .unwrap();
    ctx.provide("hostMailbox", Arc::new(mailbox.clone()), None).unwrap();
    let seen: Arc<Mutex<Vec<(String, bool)>>> = Arc::default();
    let sink = seen.clone();
    ctx.on::<ReferenceUpdated>(Arc::new(move |r: &str| {
        sink.lock().unwrap().push((r.to_owned(), crate::host_thread::is_host_thread()));
    }))
    .unwrap();
    let records = seen.clone();
    ctx.on::<RecordUpdated>(Arc::new(move |k: &str| {
        records.lock().unwrap().push((k.to_owned(), crate::host_thread::is_host_thread()));
    }))
    .unwrap();
    let fiber = ctx
        .plugin(Arc::new(LocalCredentialsPlugin), json!({"path": path.to_string_lossy(), "debounceMs": 20}), Scope::default())
        .unwrap();
    assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
    let wait_for = |count: usize| {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while seen.lock().unwrap().len() < count {
            assert!(std::time::Instant::now() < deadline, "{:?}", seen.lock().unwrap());
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    };
    let credentials = ctx.get::<Credentials>("credentials").unwrap();
    block(credentials.set(KEY, "two")).unwrap();
    wait_for(1);
    block(credentials.delete_record("mcp-client/none")).unwrap();
    block(credentials.modify_record(
        "mcp-client/srv",
        Box::new(|_| Box::pin(async { Ok(Some(CredentialRecord::Grant { payload: json!({"token": "t"}) })) })),
    ))
    .unwrap();
    wait_for(2);
    std::thread::sleep(std::time::Duration::from_millis(100));
    write_doc(&path, "version: 1\nrefs:\n  DSH_CRED_TEST: two\n  DSH_CRED_OTHER: new\n");
    // The edit changes one reference, adds one and drops the stored record.
    wait_for(4);
    let seen = seen.lock().unwrap().clone();
    let on_host = |subject: &str| (subject.to_owned(), true);
    assert_eq!(seen, [on_host(KEY), on_host("mcp-client/srv"), on_host(OTHER), on_host("mcp-client/srv")]);
    fiber.stop(&ctx);
    mailbox.shutdown();
    host_thread.join().unwrap();
}

/// GPT quickwins SHOULD-FIX: notices reach listeners in operation order even
/// when a later write's future is awaited first.
#[test]
fn notices_keep_operation_order_whichever_write_is_awaited_first() {
    let h = boot(None);
    let c = h.credentials();
    let first = c.set(KEY, "one");
    let second = c.set(OTHER, "two");
    block(second).unwrap();
    block(first).unwrap();
    assert_eq!(*h.seen.lock().unwrap(), [KEY, OTHER]);
}
