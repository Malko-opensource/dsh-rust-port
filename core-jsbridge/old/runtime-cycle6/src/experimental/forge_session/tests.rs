//! Cases translated from `packages/experimental/forge-session/tests/commands.spec.ts`.

use super::commands::*;

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|w| w.to_string()).collect()
}

fn group(subcommands: &[&[&str]], values: &[&str], flags: &[&str]) -> ForgeCommandGroup {
    ForgeCommandGroup {
        subcommands: subcommands.iter().map(|s| words(s)).collect(),
        value_options: words(values),
        flag_options: words(flags),
    }
}

/// The declarative part of `GH_COMMANDS` (forge-github/src/commands.ts).
fn gh() -> ForgeCommandRule {
    ForgeCommandRule {
        id: "gh".into(),
        version: 2.0,
        executable: "gh".into(),
        creates: vec![words(&["pr", "create"]), words(&["pr", "new"])],
        references: group(
            &[&["pr", "view"], &["pr", "edit"], &["pr", "checkout"]],
            &[
                "--repo",
                "-R",
                "--json",
                "--jq",
                "-q",
                "--template",
                "-t",
                "--title",
                "--body",
                "-b",
                "--body-file",
                "-F",
                "--base",
                "-B",
                "--add-assignee",
                "--add-label",
                "--add-project",
                "--add-reviewer",
                "--milestone",
                "-m",
                "--remove-assignee",
                "--remove-label",
                "--remove-project",
                "--remove-reviewer",
                "--branch",
            ],
            &[
                "--comments",
                "-c",
                "--web",
                "-w",
                "--detach",
                "-d",
                "--force",
                "-f",
                "--recurse-submodules",
                "--remove-milestone",
            ],
        ),
        api_requests: group(
            &[&["api"]],
            &[
                "--hostname",
                "--method",
                "-X",
                "--field",
                "-F",
                "--raw-field",
                "-f",
                "--header",
                "-H",
                "--input",
                "--jq",
                "-q",
                "--template",
                "-t",
                "--preview",
                "-p",
                "--cache",
            ],
            &[
                "--include",
                "-i",
                "--paginate",
                "--slurp",
                "--silent",
                "--verbose",
                "--allow-escape-sequences",
            ],
        ),
        change_request_path: r"\/pull\/\d+".into(),
        url_members: words(&["url"]),
    }
}

fn tea() -> ForgeCommandRule {
    ForgeCommandRule {
        id: "tea".into(),
        version: 1.0,
        executable: "tea".into(),
        creates: vec![],
        references: group(&[&["pulls", "checkout"]], &[], &[]),
        api_requests: group(&[], &[], &[]),
        change_request_path: r"\/pulls\/\d+".into(),
        url_members: vec![],
    }
}

#[test]
fn command_of_reads_the_string_command_argument() {
    assert_eq!(
        command_of(r#"{"command":"git push","description":"push"}"#).as_deref(),
        Some("git push")
    );
    for raw in [
        r#"{"command":"#,
        r#""git push""#,
        "null",
        r#"{"cmd":"git push"}"#,
        r#"{"command":["git","push"]}"#,
    ] {
        assert_eq!(command_of(raw), None, "{raw}");
    }
}

#[test]
fn validate_rule_accepts_and_rejects_as_the_original() {
    assert_eq!(validate_rule(&gh()), Ok(()));
    assert_eq!(validate_rule(&tea()), Ok(()));
    let cases: Vec<(&str, Box<dyn Fn(&mut ForgeCommandRule)>, &str)> = vec![
        ("empty id", Box::new(|r| r.id = " ".into()), "needs an id"),
        (
            "zero version",
            Box::new(|r| r.version = 0.0),
            "positive integer version",
        ),
        (
            "fractional version",
            Box::new(|r| r.version = 1.5),
            "positive integer version",
        ),
        (
            "path executable",
            Box::new(|r| r.executable = "/usr/bin/gh".into()),
            "invalid executable",
        ),
        (
            "empty sequence",
            Box::new(|r| r.references.subcommands = vec![vec![]]),
            "invalid subcommand",
        ),
        (
            "uppercase api",
            Box::new(|r| r.api_requests.subcommands = vec![words(&["API"])]),
            "invalid subcommand",
        ),
        (
            "uppercase create",
            Box::new(|r| r.creates = vec![words(&["PR", "create"])]),
            "invalid subcommand",
        ),
        (
            "no subcommand",
            Box::new(|r| {
                r.creates = vec![];
                r.references.subcommands = vec![];
                r.api_requests.subcommands = vec![];
            }),
            "names no subcommand",
        ),
        (
            "member",
            Box::new(|r| r.url_members = words(&["web url"])),
            "invalid JSON member",
        ),
        (
            "option",
            Box::new(|r| r.references.flag_options = words(&["---web"])),
            "invalid option",
        ),
        (
            "both",
            Box::new(|r| r.api_requests.flag_options = words(&["--hostname"])),
            "both a value option and a flag",
        ),
        (
            "path",
            Box::new(|r| r.change_request_path = "(".into()),
            "invalid changeRequestPath",
        ),
    ];
    for (label, change, message) in cases {
        let mut rule = gh();
        change(&mut rule);
        let err = validate_rule(&rule).unwrap_err();
        assert!(err.contains(message), "{label}: {err}");
    }
    let mut rule = gh();
    rule.executable = "/usr/bin/gh".into();
    assert_eq!(
        validate_rule(&rule).unwrap_err(),
        r#"forge-session: command rule "gh" names an invalid executable "/usr/bin/gh""#
    );
}

#[test]
fn derives_the_state_version_from_rule_ids_and_versions_in_any_order() {
    let empty = rules_version(&[]);
    assert!(empty >= 5 * (1u64 << 32) && empty < 6 * (1u64 << 32));
    let a = rules_version(&[("gh".into(), 2.0), ("tea".into(), 1.0)]);
    let b = rules_version(&[("tea".into(), 1.0), ("gh".into(), 2.0)]);
    assert_eq!(a, b);
    let gh2 = rules_version(&[("gh".into(), 2.0)]);
    let gh3 = rules_version(&[("gh".into(), 3.0)]);
    assert!(empty != gh2 && gh2 != gh3 && empty != gh3);
    // FNV-1a of "" is the offset basis.
    assert_eq!(empty, 5 * (1u64 << 32) + 0x811c_9dc5);
}

#[test]
fn parses_declared_options_in_each_form() {
    let rule = gh();
    let parse = |line: &str| arguments_of(&words(&line.split(' ').collect::<Vec<_>>()), &rule);
    let expected = Some(ForgeCommandArguments {
        kind: CommandKind::Reference,
        subcommand: words(&["pr", "view"]),
        operands: words(&["1"]),
        values: vec![("--repo".into(), "ghe.example/octo/demo".into())],
    });
    assert_eq!(
        parse("pr view 1 --repo ghe.example/octo/demo --web"),
        expected
    );
    assert_eq!(parse("pr view 1 --repo=ghe.example/octo/demo"), expected);
    assert_eq!(
        parse("pr view 1 -Rghe.example/octo/demo").unwrap().values,
        vec![("-R".to_string(), "ghe.example/octo/demo".to_string())]
    );
    assert_eq!(parse("pr view 1 -R ghe.example/octo/demo --unknown"), None);
    assert_eq!(parse("pr view 1 -X -R ghe.example/octo/demo"), None);
    assert_eq!(parse("pr view 1 --repo"), None);
    let api = parse("api --hostname github.com repos/octo/demo/pulls/12/files").unwrap();
    assert_eq!(api.kind, CommandKind::ApiRequest);
    assert_eq!(api.operands, words(&["repos/octo/demo/pulls/12/files"]));
    // `-` is positional: the selector of the original then names nothing.
    assert_eq!(
        parse("pr view - -R ghe.example/octo/demo")
            .unwrap()
            .operands,
        words(&["-"])
    );
}

#[test]
fn reads_every_page_url_after_a_creation() {
    let url = "https://github.com/octo/demo/pull/12";
    let text = [
        url,
        "see (https://github.com/octo/demo/pull/3/files) and https://github.com/octo/demo/pull/12",
        "[link](http://ghe.corp.example/team/svc/pull/7)",
        "https://github.com/octo/demo/pull/new/feat https://github.com/octo/demo/pull/12abc",
        "https://tea.example/octo/demo/pulls/4",
    ]
    .join("\n");
    let matcher = PageMatcher::new(&gh()).unwrap();
    assert_eq!(
        page_urls(&text, &[&matcher]),
        vec![
            url.to_string(),
            "https://github.com/octo/demo/pull/3".into(),
            "http://ghe.corp.example/team/svc/pull/7".into()
        ]
    );
    assert!(page_urls(&text, &[]).is_empty());
}

#[test]
fn reads_the_url_a_reference_command_prints_for_its_own_change_request() {
    let pull = |n: u32| format!("https://github.com/octo/demo/pull/{n}");
    let matcher = PageMatcher::new(&gh()).unwrap();
    let own = |text: &str| own_urls(text, &[&matcher]);
    let view = [
        "title:\tAdd it".to_string(),
        "state:\tOPEN".into(),
        format!("url:\t{}", pull(7)),
        "--".into(),
        format!("Stacked on {}", pull(8)),
        pull(9),
    ]
    .join("\n");
    assert_eq!(own(&view), vec![pull(7)]);
    assert_eq!(own(&format!("{}\n", pull(5))), vec![pull(5)]);
    let members = serde_json::json!({
        "number": 6, "url": pull(6), "body": format!("see {}", pull(8)),
        "comments": [{ "url": format!("{}#issuecomment-1", pull(6)) }]
    })
    .to_string();
    assert_eq!(own(&members), vec![pull(6)]);
    assert_eq!(
        own(&format!("{{\n  \"url\": \"{}/\"\n}}", pull(4))),
        vec![pull(4)]
    );
    assert!(own("Switched to branch 'feat'\n").is_empty());
    assert!(own(&format!("see {} for details", pull(3))).is_empty());
    let tea = PageMatcher::new(&tea()).unwrap();
    let page = "https://tea.example/octo/demo/pulls/4";
    assert_eq!(
        own_urls(&format!("{page}\n{{\"url\":\"{page}\"}}"), &[&tea]),
        vec![page.to_string()]
    );
}

#[test]
fn accepts_lookup_output_that_is_one_page_url() {
    let url = "https://github.com/octo/demo/pull/12";
    let gh = PageMatcher::new(&gh()).unwrap();
    assert_eq!(lookup_url(&format!("{url}\n"), &gh).as_deref(), Some(url));
    assert_eq!(lookup_url(&format!("{url}/"), &gh).as_deref(), Some(url));
    assert_eq!(lookup_url(&format!("{url}\n{url}"), &gh), None);
    assert_eq!(
        lookup_url(&serde_json::json!({ "url": url }).to_string(), &gh),
        None
    );
}

#[test]
fn recognizes_push_commands() {
    assert!(is_push_command("git push"));
    assert!(is_push_command("git -C repo --no-pager push origin feat"));
    assert!(!is_push_command("gitpush"));
    assert!(!is_push_command("git pushx"));
}

#[test]
fn pushed_branches_reads_created_updated_forced_and_current() {
    let text = [
        "To github.com:octo/demo.git",
        " * [new branch]      feat -> feat",
        "   1a2b3c4..5d6e7f8  main -> main",
        " + 1a2b3c4...5d6e7f8 topic -> topic (forced update)",
        " = [up to date]      stable -> stable",
        " * [new branch]      HEAD -> refs/heads/review",
    ]
    .join("\n");
    let branches: Vec<String> = pushed_branches(&text)
        .into_iter()
        .map(|p| p.branch)
        .collect();
    assert_eq!(
        branches,
        words(&["feat", "main", "topic", "stable", "review"])
    );
    assert!(pushed_branches(&text)
        .iter()
        .all(|p| p.remote == "github.com:octo/demo.git"));
}

#[test]
fn pushed_branches_excludes_rejected_deleted_tag_and_non_branch_refs() {
    let text = [
        "To https://github.com/octo/demo.git",
        " ! [rejected]        feat -> feat (fetch first)",
        " ! [remote rejected] main -> main (protected branch hook declined)",
        " - [deleted]         old",
        " * [new tag]         v1.0 -> v1.0",
        " * [new reference]   HEAD -> refs/for/main",
        "error: failed to push some refs to 'https://github.com/octo/demo.git'",
    ]
    .join("\n");
    assert!(pushed_branches(&text).is_empty());
}

#[test]
fn pushed_branches_uses_the_nearest_preceding_remote() {
    let text = [
        " * [new branch]      orphan -> orphan",
        "To fake.test:octo/one.git\r",
        " * [new branch]      feat -> feat\r",
        "To fake.test:octo/two.git",
        " * [new branch]      feat -> feat",
        " * [new branch]      feat -> feat",
    ]
    .join("\n");
    assert_eq!(
        pushed_branches(&text),
        vec![
            PushedRef {
                remote: "fake.test:octo/one.git".into(),
                branch: "feat".into()
            },
            PushedRef {
                remote: "fake.test:octo/two.git".into(),
                branch: "feat".into()
            },
        ]
    );
}

#[test]
fn same_change_request_url_ignores_scheme_case_query_fragment_and_slashes() {
    assert!(same_change_request_url(
        "https://github.com/Octo/Demo/pull/1/",
        "http://github.com/octo/demo/pull/1?tab=checks#top"
    ));
    assert!(!same_change_request_url(
        "https://github.com/octo/demo/pull/1",
        "https://github.com/octo/demo/pull/10"
    ));
    assert!(!same_change_request_url(
        "https://github.com/octo/demo/pull/1",
        "https://github.com/octo/other/pull/1"
    ));
}

#[test]
fn simple_of_reads_assignments_after_env() {
    let simple = simple_of(
        &words(&["env", "GH_HOST=ghe.example", "gh", "pr", "view"]),
        true,
    )
    .unwrap();
    assert_eq!(simple.assignments, words(&["GH_HOST=ghe.example"]));
    assert_eq!(simple.executable, "gh");
    assert_eq!(simple.words, words(&["pr", "view"]));
    assert_eq!(simple_of(&words(&["A=1"]), false), None);
}
