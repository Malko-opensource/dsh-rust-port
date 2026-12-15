//! Ports of packages/sandbox/sandbox-windows-acl/tests that run without
//! Windows: workspace-sid, path-boundary, the constructor half of acl and
//! index-failure-paths, the argument half of runner, acl-skill, and the
//! ACL-byte reads of acl.spec. Expected values marked "recorded" come from
//! running the original in Node (record-acl.mts, record-win-paths.mjs).
use super::acl_bytes::*;
use super::command_line::{build_command_line, quote_arg};
use super::runner::{self, parse_args, runner_arguments, ParsedArgs};
use super::skill::{parse_skill, register_acl_diagnosis_skill, ACL_DIAGNOSIS_SKILL, RESOURCES};
use super::*;
use crate::plugin_host::context::Scope;
use crate::plugin_host::registries::skills::Skills;
use crate::plugin_host::{Context, Plugin, Root, RootFacts};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;

fn scratch() -> tempfile::TempDir {
    tempfile::Builder::new().prefix("acl-test-").tempdir().unwrap()
}

fn text(path: &std::path::Path) -> String {
    dunce::canonicalize(path).unwrap().to_string_lossy().into_owned()
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

// ------------------------------------------------------------ workspace-sid

#[test]
fn write_sids_match_the_original_derivation() {
    // Recorded from workspaceWriteSid / tempWriteSid.
    for (path, workspace, temp) in [
        ("C:\\Users\\dev\\project", "S-1-4-386738084-617713224", "S-1-4-678844861-842721855-1"),
        ("C:\\work\\ünïcödé dir", "S-1-4-618759867-126220086", "S-1-4-998175853-457536664-1"),
        ("/projects/current", "S-1-4-405588353-11526683", "S-1-4-535665901-590501156-1"),
        ("", "S-1-4-46444773-337443993", "S-1-4-679965394-353738730-1"),
    ] {
        assert_eq!(workspace_write_sid(path), workspace, "{path}");
        assert_eq!(temp_write_sid(path), temp, "{path}");
        assert_ne!(workspace_write_sid(path), temp_write_sid(path));
    }
}

// ----------------------------------------------------------- command line

#[test]
fn arguments_quote_for_command_line_to_argv() {
    // Recorded from quoteArg / buildCommandLine.
    for (argument, quoted) in [
        ("", "\"\""),
        ("plain", "plain"),
        ("with space", "\"with space\""),
        ("a\"b", "\"a\\\"b\""),
        ("tail\\", "tail\\"),
        ("tail\\ x", "\"tail\\ x\""),
        ("C:\\path with\\", "\"C:\\path with\\\\\""),
        ("back\\\\\"slash", "\"back\\\\\\\\\\\"slash\""),
        ("\t", "\"\t\""),
        ("x\\\"y z", "\"x\\\\\\\"y z\""),
    ] {
        assert_eq!(quote_arg(argument), quoted, "{argument:?}");
    }
    assert_eq!(
        build_command_line("C:\\Program Files\\node.exe", &strings(&["-e", "console.log(\"hi\")", ""])),
        "\"C:\\Program Files\\node.exe\" -e \"console.log(\\\"hi\\\")\" \"\""
    );
}

// -------------------------------------------------------------------- abi

#[test]
fn the_grant_mask_excludes_dac_and_owner_rights() {
    assert_eq!(abi::GRANT_MASK, 1_114_454); // recorded
    assert_eq!(abi::GRANT_MASK & 0x0004_0000, 0); // WRITE_DAC
    assert_eq!(abi::GRANT_MASK & 0x0008_0000, 0); // WRITE_OWNER
}

#[test]
fn lock_names_hash_the_lowercased_path() {
    // Recorded: sha256(path.toLowerCase()).hex.slice(0, 16).
    assert_eq!(lock_file_name("C:\\Users\\Dev\\Project"), "9e6f1573284ca0ec.lock");
    assert_eq!(lock_file_name("c:\\users\\dev\\project"), "9e6f1573284ca0ec.lock");
    assert_eq!(lock_file_name("C:\\ÄÖ\\Straße"), "27ec32c3b17ae5dc.lock");
}

// -------------------------------------------------------------- acl bytes

fn sid(authority: u8, subs: &[u32]) -> Vec<u8> {
    let mut out = vec![1, subs.len() as u8, 0, 0, 0, 0, 0, authority];
    for sub in subs {
        out.extend(sub.to_le_bytes());
    }
    out
}

fn ace(kind: u8, flags: u8, mask: u32, sid: &[u8]) -> Vec<u8> {
    let size = (8 + sid.len()) as u16;
    let mut out = vec![kind, flags];
    out.extend(size.to_le_bytes());
    out.extend(mask.to_le_bytes());
    out.extend(sid);
    out
}

fn acl(aces: &[Vec<u8>]) -> Vec<u8> {
    let body: usize = aces.iter().map(Vec::len).sum();
    let mut out = vec![2, 0];
    out.extend(((8 + body) as u16).to_le_bytes());
    out.extend((aces.len() as u16).to_le_bytes());
    out.extend([0, 0]);
    for entry in aces {
        out.extend(entry);
    }
    out
}

#[test]
fn exact_entries_are_read_from_acl_bytes() {
    let ours = sid(4, &[386_738_084, 617_713_224]);
    let other = sid(4, &[1, 2]);
    let world = sid(1, &[0]);
    let low = sid(16, &[0x1000]);
    let grant = ace(abi::ACCESS_ALLOWED_ACE_TYPE, abi::SUB_CONTAINERS_AND_OBJECTS_INHERIT, abi::GRANT_MASK, &ours);
    let deny = ace(abi::ACCESS_DENIED_ACE_TYPE, abi::CONTAINER_INHERIT_ACE, abi::FILE_DELETE_CHILD, &world);
    let dacl = acl(&[deny.clone(), grant.clone()]);
    assert!(has_exact_grant(&dacl, &ours));
    assert!(!has_exact_grant(&dacl, &other));
    assert!(has_exact_deny(&dacl, &world));
    assert!(!has_exact_deny(&acl(&[grant.clone()]), &world));
    // Inheritance and mask must match exactly.
    assert!(!has_exact_grant(&acl(&[ace(0, 0x2, abi::GRANT_MASK, &ours)]), &ours));
    assert!(!has_exact_grant(&acl(&[ace(0, 0x3, abi::GRANT_MASK | 0x0004_0000, &ours)]), &ours));
    let label = acl(&[ace(abi::SYSTEM_MANDATORY_LABEL_ACE_TYPE, 0x3, abi::SYSTEM_MANDATORY_LABEL_NO_WRITE_UP, &low)]);
    assert!(has_exact_label(&label, &low));
    assert!(!has_exact_label(&label, &world));
    // A foreign capability grant keeps the shared label; our own does not count.
    assert!(!has_foreign_grant(&dacl, &ours));
    let both = acl(&[grant.clone(), ace(0, 0x3, abi::GRANT_MASK, &other)]);
    assert!(has_foreign_grant(&both, &ours));
    assert!(!has_foreign_grant(&acl(&[ace(0, 0x3, abi::FILE_DELETE_CHILD, &other)]), &ours));
    // Malformed ACLs read as "no entry" and "no foreign grant".
    let mut truncated = dacl.clone();
    truncated.truncate(dacl.len() - 4);
    assert!(!has_exact_grant(&truncated, &ours));
    // The scan stops at a match: an overstated ACE count after it is never read,
    // while an implausible ACE before the match ends the scan.
    let mut lying = dacl.clone();
    lying[4] = 5;
    assert!(has_exact_grant(&lying, &ours));
    assert!(!has_exact_grant(&lying, &other));
    assert!(!has_foreign_grant(&[0u8; 4], &ours));
    let mut tiny_ace = acl(&[grant.clone()]);
    tiny_ace[8 + 2] = 4; // AceSize below the 8-byte header
    assert!(!has_exact_grant(&tiny_ace, &ours));
    // SID comparison covers revision, authority and every sub-authority.
    assert!(same_sid_at(&ours, 0, &ours.clone(), 0));
    assert!(!same_sid_at(&ours, 0, &other, 0));
    assert!(!same_sid_at(&sid(5, &[1, 2]), 0, &other, 0));
    assert!(!same_sid_at(&ours, 0, &ours[..10], 0));
    assert_eq!(sid_length(&ours), Some(16));
}

// ---------------------------------------------------------- path boundary

#[test]
fn temp_roots_inside_the_workspace_are_rejected() {
    let workspace = scratch();
    let outside = scratch();
    let ws = text(workspace.path());
    let inner = workspace.path().join("tmp");
    std::fs::create_dir(&inner).unwrap();
    let inner = text(&inner);
    assert!(is_temp_root_inside_workspace(&ws, &inner).unwrap());
    assert!(is_temp_root_inside_workspace(&ws, &ws).unwrap());
    assert!(!is_temp_root_inside_workspace(&ws, &text(outside.path())).unwrap());
    assert_eq!(
        assert_temp_root_outside_workspace(&ws, &inner).unwrap_err().to_string(),
        format!("Windows ACL temp root must be outside the workspace: workspace={ws}; temp={inner}")
    );
    // A sibling sharing a name prefix is outside.
    let sibling = format!("{ws}-sibling");
    std::fs::create_dir(&sibling).unwrap();
    assert!(!is_temp_root_inside_workspace(&ws, &sibling).unwrap());
    std::fs::remove_dir(&sibling).unwrap();
    // An unresolvable path is an error, not "outside".
    assert!(is_temp_root_inside_workspace(&ws, &format!("{ws}/missing")).is_err());
}

#[test]
fn private_temp_must_be_disjoint_both_ways() {
    let workspace = scratch();
    let ws = text(workspace.path());
    let inner = workspace.path().join("t");
    std::fs::create_dir(&inner).unwrap();
    let inner = text(&inner);
    let outside = scratch();
    let out = text(outside.path());
    path_boundary::assert_private_temp_disjoint(&[ws.clone()], &out).unwrap();
    for (writable, temp) in [(ws.clone(), inner.clone()), (inner.clone(), ws.clone())] {
        assert_eq!(
            path_boundary::assert_private_temp_disjoint(&[writable.clone()], &temp).unwrap_err().to_string(),
            format!("AclSandbox private temp directory must be disjoint from writable directories: writable={writable}; temp={temp}")
        );
    }
}

// -------------------------------------------------------------- AclSandbox

#[test]
fn the_constructor_rejects_incoherent_options() {
    let workspace = scratch();
    let ws = text(workspace.path());
    let sid = workspace_write_sid(&ws);
    let tsid = temp_write_sid("/t");
    let write = |temp: Option<Option<&str>>, write_sid: Option<&str>, temp_sid: Option<&str>| AclSandboxOptions {
        writable_dirs: vec![ws.clone()],
        temp_dir: temp.map(|temp| temp.map(str::to_owned)),
        write_sid: write_sid.map(str::to_owned),
        temp_write_sid: temp_sid.map(str::to_owned),
        mode: AclMode::WorkspaceWrite,
        manage_dacls: true,
    };
    let read = |temp: Option<Option<&str>>, write_sid: Option<&str>, temp_sid: Option<&str>| AclSandboxOptions {
        mode: AclMode::ReadOnly,
        writable_dirs: Vec::new(),
        ..write(temp, write_sid, temp_sid)
    };
    let missing = format!("{ws}/missing");
    let error = |options: AclSandboxOptions| AclSandbox::new(options).err().expect("rejected").to_string();
    assert_eq!(
        error(AclSandboxOptions { writable_dirs: vec![missing.clone()], ..write(Some(None), Some(&sid), None) }),
        // The message names `path.resolve(dir)`, which on Windows respells `/` as `\`.
        format!(
            "AclSandbox writable dir does not exist or is not a directory: {}",
            if cfg!(windows) { missing.replace('/', "\\") } else { missing.clone() }
        )
    );
    for (options, message) in [
        (write(Some(None), None, None), "AclSandbox workspace-write requires a write SID — derive it from the workspace via workspaceWriteSid()"),
        (write(None, Some(&sid), None), "AclSandbox workspace-write requires an explicit private temp directory or null"),
        (read(Some(Some("/t")), None, None), "AclSandbox read-only does not accept a temp directory"),
        (read(None, Some(&sid), None), "AclSandbox read-only does not accept write SIDs"),
        (read(Some(None), None, Some(&tsid)), "AclSandbox read-only does not accept write SIDs"),
        (write(Some(Some("/t")), Some(&sid), None), "AclSandbox workspace-write with temp requires a temp write SID — derive it via tempWriteSid()"),
        (write(Some(None), Some(&sid), Some(&tsid)), "AclSandbox temp write SID requires a temp directory"),
        (write(Some(Some("/t")), Some(&sid), Some(&sid)), "AclSandbox workspace and temp write SIDs must be distinct"),
    ] {
        assert_eq!(error(options), message);
    }
    // Coherent options construct; relative writable dirs resolve.
    let sandbox = AclSandbox::new(write(Some(None), Some(&sid), None)).unwrap();
    assert_eq!(sandbox.writable_dirs, [ws.clone()]);
    assert_eq!(sandbox.temp_dir(), None);
    AclSandbox::new(read(None, None, None)).unwrap();
    AclSandbox::new(read(Some(None), None, None)).unwrap();
}

#[cfg(not(windows))]
#[test]
fn init_checks_the_temp_dir_then_fails_closed_off_windows() {
    let workspace = scratch();
    let ws = text(workspace.path());
    let options = |temp: &str| AclSandboxOptions {
        writable_dirs: vec![ws.clone()],
        temp_dir: Some(Some(temp.to_owned())),
        write_sid: Some(workspace_write_sid(&ws)),
        temp_write_sid: Some(temp_write_sid(temp)),
        mode: AclMode::WorkspaceWrite,
        manage_dacls: true,
    };
    let missing = format!("{ws}-missing-temp");
    let error = AclSandbox::new(options(&missing)).unwrap().init().unwrap_err();
    assert_eq!(error.to_string(), format!("AclSandbox temp dir does not exist or is not a directory: {missing}"));
    let error = AclSandbox::new(options(&ws)).unwrap().init().unwrap_err();
    assert!(error.to_string().starts_with("AclSandbox private temp directory must be disjoint"), "{error}");
    let outside = scratch();
    let error = AclSandbox::new(options(&text(outside.path()))).unwrap().init().unwrap_err();
    assert_eq!(error.to_string(), "AclSandbox requires Windows");
}

#[test]
fn win32_errors_format_like_the_original() {
    assert_eq!(AclError::win32("CreateRestrictedToken", 5, Some("restricting SIDs: 4".into())).to_string(), "CreateRestrictedToken failed (Win32 5): restricting SIDs: 4");
    assert_eq!(AclError::win32("GetTempPathW", 0, None).to_string(), "GetTempPathW failed (Win32 0)");
    assert_eq!(AclError::win32("X", 1, None).name(), "Win32Error");
    assert_eq!(error::WIN32_ERROR, "WIN32_ERROR");
}

// ----------------------------------------------------------------- runner

fn run(args: &[&str]) -> (i32, String) {
    runner::run_for_test(&strings(args))
}

#[test]
fn runner_arguments_parse_and_fail_with_the_signature() {
    let parsed = parse_args(&strings(&["--workspace", "/w", "--temp", "/t", "--mode", "read-only", "--", "cmd", "/c", "exit 0"])).unwrap();
    assert_eq!(parsed, ParsedArgs {
        workspace: "/w".into(),
        temp: "/t".into(),
        mode: AclMode::ReadOnly,
        write_sid: None,
        temp_write_sid: None,
        command: "cmd".into(),
        args: strings(&["/c", "exit 0"]),
    });
    // The wrapped argv is opaque after `--`, flags included.
    assert_eq!(parse_args(&strings(&["--workspace", "/w", "--temp", "/t", "--mode", "read-only", "--", "--mode", "x"])).unwrap().args, ["x"]);
    for (args, detail) in [
        (vec!["--workspace"], "missing value after --workspace"),
        (vec!["--bogus", "x"], "unknown argument: --bogus"),
        (vec!["--temp", "/t", "--mode", "read-only", "--", "c"], "missing --workspace"),
        (vec!["--workspace", "/w", "--mode", "read-only", "--", "c"], "missing --temp"),
        (vec!["--workspace", "/w", "--temp", "/t", "--", "c"], "unknown mode: undefined"),
        (vec!["--workspace", "/w", "--temp", "/t", "--mode", "yolo", "--", "c"], "unknown mode: yolo"),
        (vec!["--workspace", "/w", "--temp", "/t", "--mode", "read-only", "--"], "missing command after --"),
        (vec!["--workspace", "/w", "--temp", "/t", "--mode", "read-only"], "missing command after --"),
    ] {
        assert_eq!(parse_args(&strings(&args)).unwrap_err(), detail, "{args:?}");
        assert_eq!(run(&args), (127, format!("windows-acl-run: {detail}\n")));
    }
}

#[test]
fn runner_prechecks_directories_and_the_sid_pair() {
    let workspace = scratch();
    let temp_root = scratch();
    let ws = text(workspace.path());
    let tr = text(temp_root.path());
    let missing = format!("{ws}/missing");
    assert_eq!(run(&["--workspace", &missing, "--temp", &tr, "--mode", "read-only", "--", "c"]).1, format!("windows-acl-run: --workspace is not an existing directory: {missing}\n"));
    assert_eq!(run(&["--workspace", &ws, "--temp", &missing, "--mode", "read-only", "--", "c"]).1, format!("windows-acl-run: --temp is not an existing directory: {missing}\n"));
    assert_eq!(run(&["--workspace", &ws, "--temp", &tr, "--mode", "read-only", "--write-sid", "S-1-4-1-1", "--", "c"]).1, "windows-acl-run: read-only does not accept --write-sid or --temp-write-sid\n");
    assert_eq!(run(&["--workspace", &ws, "--temp", &tr, "--mode", "workspace-write", "--write-sid", "S-1-4-1-1", "--", "c"]).1, "windows-acl-run: workspace-write requires --write-sid and --temp-write-sid together\n");
    let inner = workspace.path().join("tmp");
    std::fs::create_dir(&inner).unwrap();
    let inner = text(&inner);
    assert_eq!(run(&["--workspace", &ws, "--temp", &inner, "--mode", "workspace-write", "--", "c"]).1, format!("windows-acl-run: Windows ACL temp root must be outside the workspace: workspace={ws}; temp={inner}\n"));
    // Read-only accepts a temp root inside the workspace: the failure is the
    // later one, never the temp-root refusal (nor, on Windows, token setup:
    // only the spawn of the missing command `c`).
    let (code, stderr) = run(&["--workspace", &ws, "--temp", &inner, "--mode", "read-only", "--", "c"]);
    assert_eq!(code, 127);
    if cfg!(windows) {
        // Unverified without Windows: the exact spawn-stage API depends on the
        // test harness's std handles, so only the earlier stages are excluded.
        for stage in ["temp root", "Token", "SetEntriesInAcl", "SetNamedSecurityInfo", "ConvertStringSidToSid"] {
            assert!(!stderr.contains(stage), "{stderr}");
        }
    } else {
        assert_eq!(stderr, "windows-acl-run: the Windows ACL runner requires Windows\n");
    }
    // The seam's SIDs must derive from their paths.
    let parsed = |write: &str, temp: &str| ParsedArgs {
        workspace: ws.clone(),
        temp: tr.clone(),
        mode: AclMode::WorkspaceWrite,
        write_sid: Some(write.into()),
        temp_write_sid: Some(temp.into()),
        command: "c".into(),
        args: Vec::new(),
    };
    let (wsid, tsid) = (workspace_write_sid(&ws), temp_write_sid(&tr));
    assert_eq!(runner::check_seam_sids(&parsed(&wsid, &tsid)), Ok((wsid.clone(), tsid.clone())));
    assert_eq!(runner::check_seam_sids(&parsed("S-1-4-1-1", &tsid)).unwrap_err(), "--write-sid does not match --workspace");
    assert_eq!(runner::check_seam_sids(&parsed(&wsid, &wsid)).unwrap_err(), "--temp-write-sid does not match --temp");
}

#[test]
fn the_binary_dispatches_only_its_runner_mode() {
    let os = |args: &[&str]| args.iter().map(std::ffi::OsString::from).collect::<Vec<_>>();
    let mut stderr = Vec::new();
    assert_eq!(runner::dispatch_args(os(&["dsh"]), &mut stderr), None);
    assert_eq!(runner::dispatch_args(os(&["dsh", "chat", "--sandbox-acl-runner"]), &mut stderr), None);
    assert!(stderr.is_empty());
    // Runner mode: a runner-side failure is 127 with the signature line.
    let code = runner::dispatch_args(os(&["dsh", "--sandbox-acl-runner", "--mode", "nonsense"]), &mut stderr);
    assert_eq!(code, Some(127));
    assert!(String::from_utf8(stderr).unwrap().starts_with("windows-acl-run: "));
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        let mut stderr = Vec::new();
        let mut argv = os(&["dsh", "--sandbox-acl-runner", "--workspace"]);
        argv.push(std::ffi::OsString::from_vec(vec![b'/', 0xff]));
        assert_eq!(runner::dispatch_args(argv, &mut stderr), Some(127));
        assert!(String::from_utf8(stderr).unwrap().starts_with("windows-acl-run: runner arguments must be valid Unicode"));
    }
}

#[test]
fn the_runner_argv_is_one_prefix_plus_the_contract() {
    let prefix = runner::runner_argv_prefix().unwrap();
    assert_eq!(prefix.len(), 2);
    assert_eq!(prefix[1], "--sandbox-acl-runner");
    assert_eq!(
        runner_arguments("/w", "/t", AclMode::WorkspaceWrite, Some(("S-1-4-1-2", "S-1-4-3-4-1")), &strings(&["git", "status"])),
        strings(&["--workspace", "/w", "--temp", "/t", "--mode", "workspace-write", "--write-sid", "S-1-4-1-2", "--temp-write-sid", "S-1-4-3-4-1", "--", "git", "status"])
    );
    let parsed = parse_args(&runner_arguments("/w", "/t", AclMode::ReadOnly, None, &strings(&["cmd"]))).unwrap();
    assert_eq!((parsed.mode, parsed.command.as_str()), (AclMode::ReadOnly, "cmd"));
}

// ------------------------------------------------------------------ skill

#[test]
fn the_packaged_skill_parses() {
    let (description, content) = parse_skill(RESOURCES[0].1, "SKILL.md").unwrap();
    assert!(description.starts_with("Use on Windows for unexpected DSH sandbox access denials"), "{description}");
    assert!(content.starts_with("# Diagnose Windows sandbox ACL failures"), "{content}");
    assert!(RESOURCES[1].1.len() > 10_000);
    assert_eq!(parse_skill("no frontmatter", "p").unwrap_err(), "dsh-sandbox-windows-acl: p has no YAML frontmatter");
    assert_eq!(parse_skill("---\nname: x\n---\nbody", "p").unwrap_err(), "dsh-sandbox-windows-acl: p has no description");
    assert_eq!(parse_skill("---\ndescription: ''\n---\nbody", "p").unwrap_err(), "dsh-sandbox-windows-acl: p has no description");
    assert_eq!(parse_skill("---\r\ndescription: d\r\n---\r\n\n  body  \n", "p").unwrap(), ("d".into(), "body".into()));
    assert_eq!(parse_skill("---\ndescription: d\n---", "p").unwrap(), ("d".into(), String::new()));
    // The first fence closing a line wins; `---x` does not close.
    assert_eq!(parse_skill("---\ndescription: d\n---x\n---\nbody", "p").unwrap_err(), "dsh-sandbox-windows-acl: p has no description");
}

#[tokio::test]
async fn the_skill_registration_owns_its_resource_copy() {
    let home = scratch();
    let ctx = Root::new(RootFacts {
        home: home.path().to_path_buf(),
        cwd: "/".into(),
        env: HashMap::new(),
        platform: "win32",
        resolve_package: Box::new(|_| None),
    });
    let skills = Skills::new();
    ctx.provide("skills", skills.clone(), None).unwrap();
    struct Register;
    impl Plugin for Register {
        fn name(&self) -> &str {
            "acl-skill"
        }
        fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
            register_acl_diagnosis_skill(ctx)
        }
    }
    let gate = ctx.provide("acl-skill-gate", Arc::new(()), None).unwrap();
    let scope = Scope { inject: vec!["acl-skill-gate".into()], ..Scope::default() };
    let fiber = ctx.plugin(Arc::new(Register), json!({}), scope).unwrap();
    assert!(fiber.error().is_none(), "{:?}", fiber.error());
    let skill = skills.get(ACL_DIAGNOSIS_SKILL).unwrap();
    assert_eq!(skill.provider, "dsh-windows-acl");
    assert!(skill.content.starts_with("# Diagnose Windows sandbox ACL failures"));
    let directory = std::path::PathBuf::from(skill.resource_base.as_ref().unwrap()["path"].as_str().unwrap());
    assert_eq!(skill.resource_base.as_ref().unwrap()["kind"], "directory");
    for (relative, contents) in RESOURCES {
        assert_eq!(std::fs::read_to_string(directory.join(relative)).unwrap(), contents);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(directory.join(relative)).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
    }
    gate.dispose();
    assert!(skills.get(ACL_DIAGNOSIS_SKILL).is_none());
    assert!(!directory.exists());
}
