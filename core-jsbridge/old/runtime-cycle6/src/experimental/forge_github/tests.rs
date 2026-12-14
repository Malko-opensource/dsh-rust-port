//! Cases translated from `packages/experimental/forge-github/tests/{urls,commands}.spec.ts`.
//! Command lines go through a test-only word splitter instead of the shell tokenizer, which is
//! not ported; each case keeps the words `shell-quote` produces for it.

use super::commands::{gh_commands, select, Selection};
use super::urls::*;
use crate::experimental::forge_session::commands::{arguments_of, simple_of};
use std::collections::HashMap;

fn loc(host: &str, owner: &str, name: &str) -> Location {
    Location {
        host: host.into(),
        owner: owner.into(),
        name: name.into(),
    }
}

#[test]
fn parses_remote_urls() {
    let demo = loc("github.com", "octo", "demo");
    for (url, expected) in [
        ("https://github.com/octo/demo.git", demo.clone()),
        ("https://user:secret@GitHub.com/octo/demo", demo.clone()),
        ("http://github.com/octo/demo/", demo.clone()),
        ("ssh://git@github.com:22/octo/demo.git", demo.clone()),
        (
            "https://ghe.example.com:8443/team/repo.git",
            loc("ghe.example.com:8443", "team", "repo"),
        ),
        (
            "http://ghe.example.com:8080/team/repo",
            loc("ghe.example.com:8080", "team", "repo"),
        ),
        (
            "SSH://git@ghe.example.com:7999/team/repo.git",
            loc("ghe.example.com", "team", "repo"),
        ),
        ("git://github.com/octo/demo", demo.clone()),
        ("git@github.com:octo/demo.git", demo.clone()),
        ("github.com:octo/demo.git", demo.clone()),
        (
            "  git@ghe.corp.example:team/svc.GIT  ",
            loc("ghe.corp.example", "team", "svc"),
        ),
        (
            "https://github.com/octo/my.repo-name_1.git",
            loc("github.com", "octo", "my.repo-name_1"),
        ),
    ] {
        assert_eq!(parse_remote_url(url), Some(expected), "{url}");
    }
    for url in [
        "https://github.com/octo",
        "https://github.com/octo/demo/extra",
        "/local/path/repo.git",
        "file:///tmp/repo.git",
        "C:/repo",
        "git@github.com:octo/../demo",
        "git@github.com:../demo",
        "https://github.com/oc to/demo",
        "not a url",
    ] {
        assert_eq!(parse_remote_url(url), None, "{url}");
    }
    assert!(!is_segment(".") && !is_segment("..") && is_segment("demo.js"));
}

#[test]
fn parses_pull_request_urls() {
    let remote = parse_remote_url("https://ghe.example.com:8443/team/repo.git").unwrap();
    assert_eq!(
        parse_pull_request_url("https://ghe.example.com:8443/team/repo/pull/1"),
        Some((remote, 1))
    );
    let demo = loc("github.com", "octo", "demo");
    assert_eq!(
        parse_pull_request_url("https://github.com/octo/demo/pull/12"),
        Some((demo.clone(), 12))
    );
    assert_eq!(
        parse_pull_request_url("https://GITHUB.com/octo/demo/pull/12/files?diff=split#top"),
        Some((demo, 12))
    );
    assert_eq!(
        parse_pull_request_url("http://ghe.corp.example/team/svc/pull/3"),
        Some((loc("ghe.corp.example", "team", "svc"), 3))
    );
    for url in [
        "https://github.com/octo/demo/issues/12",
        "https://github.com/octo/demo/pull/0",
        "https://github.com/octo/demo/pull/99999999999999999999",
        "https://github.com/o o/demo/pull/1",
        "https://github.com/octo/demo/pulls/1",
    ] {
        assert_eq!(parse_pull_request_url(url), None, "{url}");
    }
    assert!(is_commit(&"a".repeat(40)) && is_commit(&"F".repeat(64)) && !is_commit("abc"));
}

/// Words of a command line as `shell-quote` gives them, for the plain cases below: quotes are
/// removed, and the line stops at a pipe or `2>&1`.
pub(crate) fn split(line: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut quote: Option<char> = None;
    let mut started = false;
    for c in line.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => word.push(c),
            None if c == '\'' || c == '"' => {
                quote = Some(c);
                started = true;
            }
            None if c == ' ' => {
                if started || !word.is_empty() {
                    words.push(std::mem::take(&mut word));
                }
                started = false;
            }
            None => word.push(c),
        }
    }
    if started || !word.is_empty() {
        words.push(word);
    }
    let end = words
        .iter()
        .position(|w| w == "|" || w == "2>&1")
        .unwrap_or(words.len());
    words.truncate(end);
    words
}

pub(crate) fn named(line: &str) -> Option<Selection> {
    let simple = simple_of(&split(line), true)?;
    let mut environment = HashMap::new();
    for assignment in &simple.assignments {
        let (k, v) = assignment.split_once('=').expect("assignment");
        environment.insert(k.to_string(), v.to_string());
    }
    let rule = gh_commands();
    let args = arguments_of(&simple.words, &rule)?;
    select(&args, &environment)
}

#[test]
fn names_the_pull_request_of_reference_commands() {
    let url = Selection::Url("https://ghe.example/octo/demo/pull/5960".into());
    for command in [
        "gh pr view 5960 --repo ghe.example/octo/demo --json number,title,body 2>&1 | head -200",
        "gh -R ghe.example/octo/demo pr view --json number 5960",
        "gh pr edit --repo=\"ghe.example/octo/demo\" --title \"New title\" 5960",
        "gh pr checkout -Rghe.example/octo/demo '5960'",
        "GH_HOST=ghe.example gh pr view 5960 -R octo/demo",
        "env GH_HOST=ghe.example gh pr view 5960 -R octo/demo",
        "GH_HOST=other.example gh pr view 5960 -R ghe.example/octo/demo",
        "gh pr view 5960 -R https://ghe.example/octo/demo.git",
        "gh pr view --json title 'https://ghe.example/octo/demo/pull/5960/files'",
        "gh pr view --comments 5960 -R ghe.example/octo/demo",
        "gh pr edit 5960 --title=Fixed -R ghe.example/octo/demo",
    ] {
        assert_eq!(named(command), Some(url.clone()), "{command}");
    }
}

fn argv(text: &str) -> Selection {
    Selection::Lookup(text.split(' ').map(str::to_string).collect())
}

#[test]
fn looks_up_a_repository_without_a_host() {
    assert_eq!(
        named("gh pr view 5960 --repo deepseek-harness/deepseek-harness --json number,title,body 2>&1 | head -200"),
        Some(argv("gh pr view 5960 --repo deepseek-harness/deepseek-harness --json url --jq .url"))
    );
    assert_eq!(
        named("GH_HOST= gh pr view 12 -R octo/demo"),
        Some(argv("gh pr view 12 --repo octo/demo --json url --jq .url"))
    );
}

#[test]
fn names_nothing_for_unsupported_or_ambiguous_input() {
    for command in [
        "gh pr view topic -R ghe.example/octo/demo",
        "gh pr view - -R ghe.example/octo/demo",
        "gh pr edit --title 5960 --repo ghe.example/octo/demo",
        "gh pr view 5960 --unknown 42 --repo ghe.example/octo/demo",
        "gh pr view 5960 --repo",
        "gh pr view 5960 --repo=",
        "gh pr view 5960 -R bad/repo/extra/path",
        "gh pr view 5960 -R ghe.example/octo/..",
        "gh pr view 99999999999999999999 -R ghe.example/octo/demo",
        "gh pr view 1 2 -R ghe.example/octo/demo",
        "gh pr view --json",
        "gh pr view --help -R ghe.example/octo/demo",
        "gh pr edit --title --repo ghe.example/octo/demo 5960",
        "gh pr list -R ghe.example/octo/demo",
        "gh pr view",
    ] {
        assert_eq!(named(command), None, "{command}");
    }
}

#[test]
fn names_the_pull_request_a_rest_path_names() {
    for (command, url) in [
        ("gh api --hostname ghe.example repos/octo/demo/pulls/5960", "https://ghe.example/octo/demo/pull/5960"),
        ("GH_HOST=ghe.example gh api repos/octo/demo/pulls/5960/files --paginate", "https://ghe.example/octo/demo/pull/5960"),
        ("gh api -f body=LGTM -X POST /repos/octo/demo/pulls/5960/reviews --hostname=github.com --jq .id", "https://github.com/octo/demo/pull/5960"),
    ] {
        assert_eq!(named(command), Some(Selection::Url(url.into())), "{command}");
    }
    assert_eq!(
        named("gh api repos/octo/demo/pulls/12"),
        Some(argv("gh pr view 12 --repo octo/demo --json url --jq .url"))
    );
    assert_eq!(
        named("gh api 'repos/{owner}/{repo}/pulls/12/comments'"),
        Some(argv("gh pr view 12 --json url --jq .url"))
    );
    assert_eq!(
        named("gh api repos/:owner/:repo/pulls/12"),
        Some(argv("gh pr view 12 --json url --jq .url"))
    );
}
