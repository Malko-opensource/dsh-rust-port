//! git-transport.spec.ts and github-connection.spec.ts cases that run real
//! Git against local repositories (`insteadOf` rewrites in an isolated
//! global configuration); nothing reaches the network.
use super::super::install_spec::parse_install_spec;
use super::*;
use std::fs;
use tokio::sync::watch;

const SPEC: &str = "git+https://git.example/team/sub/plugin.git#aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa&path:/packages/a";
const SSH_SPEC: &str = "git+ssh://git@git.example/team/sub/plugin.git#aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa&path:/packages/a";

struct Fixture {
    dir: tempfile::TempDir,
    config: std::path::PathBuf,
    repository: String,
    env: Vec<(String, String)>,
}

fn git(env: &[(String, String)], args: &[&str]) {
    let status = std::process::Command::new("git").args(args).envs(env.iter().map(|(k, v)| (k, v))).output().unwrap();
    assert!(status.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&status.stderr));
}

fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("git.config");
    fs::write(&config, "").unwrap();
    let env = vec![
        ("GIT_CONFIG_GLOBAL".to_owned(), config.to_string_lossy().into_owned()),
        ("GIT_CONFIG_NOSYSTEM".to_owned(), "1".to_owned()),
    ];
    let repository = dir.path().join("plugin.git");
    let work = dir.path().join("work");
    git(&env, &["init", "--bare", repository.to_str().unwrap()]);
    git(&env, &["init", work.to_str().unwrap()]);
    git(&env, &["-C", work.to_str().unwrap(), "-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false", "commit", "--allow-empty", "-m", "init"]);
    git(&env, &["-C", work.to_str().unwrap(), "push", repository.to_str().unwrap(), "HEAD:refs/heads/main"]);
    git(&env, &["-C", repository.to_str().unwrap(), "symbolic-ref", "HEAD", "refs/heads/main"]);
    let repository = format!("file://{}", repository.display());
    Fixture { dir, config, repository, env }
}

impl Fixture {
    async fn choose(&self, spec: &str, signal: &watch::Receiver<bool>) -> String {
        choose_git_transport(&parse_install_spec(spec).unwrap(), self.dir.path(), 5000, signal, &self.env).await
    }
}

fn live() -> (watch::Sender<bool>, watch::Receiver<bool>) {
    watch::channel(false)
}

#[tokio::test]
async fn keeps_the_https_spec_when_https_can_read_the_repository() {
    let f = fixture();
    fs::write(&f.config, format!("[url \"{}\"]\n insteadOf = https://git.example/team/sub/plugin.git\n insteadOf = ssh://git@git.example/team/sub/plugin.git\n", f.repository)).unwrap();
    let (_tx, rx) = live();
    assert_eq!(f.choose(SPEC, &rx).await, SPEC);
}

#[tokio::test]
async fn installs_over_ssh_when_only_ssh_can_read_the_repository() {
    let f = fixture();
    fs::write(&f.config, format!("[url \"file:///nonexistent/http/\"]\n insteadOf = https://git.example/\n insteadOf = http://git.example/\n[url \"{}\"]\n insteadOf = ssh://git@git.example/team/sub/plugin.git\n", f.repository)).unwrap();
    let (_tx, rx) = live();
    assert_eq!(f.choose(SPEC, &rx).await, SSH_SPEC);
    assert_eq!(f.choose("git+https://git.example/team/sub/plugin.git#semver:<2 >1", &rx).await, "git+ssh://git@git.example/team/sub/plugin.git#semver:<2 >1");
    assert_eq!(f.choose("git+http://git.example/team/sub/plugin.git", &rx).await, "git+ssh://git@git.example/team/sub/plugin.git");
}

#[tokio::test]
async fn keeps_the_spec_when_neither_transport_can_read_it_or_after_cancellation() {
    let f = fixture();
    fs::write(&f.config, "[url \"file:///nonexistent/http/\"]\n insteadOf = https://git.example/\n[url \"file:///nonexistent/plugin.git\"]\n insteadOf = ssh://git@git.example/\n").unwrap();
    let (tx, rx) = live();
    assert_eq!(f.choose(SPEC, &rx).await, SPEC);
    // After cancellation no probe reads anything, so the spec stays even where SSH could read it.
    fs::write(&f.config, format!("[url \"{}\"]\n insteadOf = ssh://git@git.example/team/sub/plugin.git\n", f.repository)).unwrap();
    tx.send(true).unwrap();
    assert_eq!(f.choose(SPEC, &rx).await, SPEC);
}

#[test]
fn leaves_hosted_registry_ssh_and_credentialed_specs_to_pnpm() {
    for spec in [
        "@acme/plugin",
        "github:acme/plugin",
        "https://gitlab.com/acme/plugin.git",
        "git+https://github.com/acme/plugin.git#main",
        "git+ssh://git@git.example/team/plugin.git",
        "git@git.example:team/plugin.git",
        "git+https://person:token@git.example/team/plugin.git",
        "git+https://git.example/team/plugin.git?ref=x",
    ] {
        assert_eq!(ssh_git_spec(&parse_install_spec(spec).unwrap()), None, "{spec}");
    }
    assert_eq!(ssh_git_spec(&parse_install_spec(SPEC).unwrap()).as_deref(), Some(SSH_SPEC));
}

#[tokio::test]
async fn github_connection_checks_only_github_repositories() {
    let f = fixture();
    let (_tx, rx) = live();
    for spec in ["@acme/plugin", "https://gitlab.com/acme/plugin.git"] {
        assert!(check_github_connection(&parse_install_spec(spec).unwrap(), f.dir.path(), 3000, 8192, &rx, &f.env).await.unwrap().is_none());
    }
    assert!(!f.dir.path().join(".plugin-manager/logs").exists());
}

#[tokio::test]
async fn a_reachable_repository_passes_and_a_refused_one_is_reported_with_its_log() {
    let f = fixture();
    fs::write(&f.config, format!("[url \"{}\"]\n insteadOf = https://github.com/acme/plugin\n", f.repository)).unwrap();
    let (_tx, rx) = live();
    let spec = parse_install_spec("github:acme/plugin").unwrap();
    assert!(check_github_connection(&spec, f.dir.path(), 5000, 8192, &rx, &f.env).await.unwrap().is_none());
    fs::write(&f.config, "[url \"file:///nonexistent/missing.git\"]\n insteadOf = https://github.com/acme/plugin\n").unwrap();
    let failure = check_github_connection(&spec, f.dir.path(), 5000, 4, &rx, &f.env).await.unwrap().unwrap();
    assert_eq!(failure.argv, ["git", "-c", "credential.helper=", "ls-remote", "--", "https://github.com/acme/plugin", "HEAD"]);
    assert_eq!(failure.result["truncated"], true);
    assert_eq!(failure.output().len(), 4);
    assert_eq!(failure.kind(), "unknown");
    let log = fs::read_to_string(failure.result["logPath"].as_str().unwrap()).unwrap();
    assert!(log.ends_with(failure.output()) && log.len() > 4);
}

#[tokio::test]
async fn keeps_url_user_information_out_of_the_recorded_command_line() {
    let f = fixture();
    fs::write(&f.config, "[url \"file:///nonexistent/missing.git\"]\n insteadOf = https://user:token@github.com/acme/plugin.git\n").unwrap();
    let (_tx, rx) = live();
    let spec = parse_install_spec("git+https://user:token@github.com/acme/plugin.git").unwrap();
    let failure = check_github_connection(&spec, f.dir.path(), 5000, 8192, &rx, &f.env).await.unwrap().unwrap();
    assert_eq!(failure.argv[5], "https://github.com/acme/plugin.git");
}
