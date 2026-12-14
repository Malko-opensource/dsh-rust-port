//! Cases translated from `packages/experimental/forge-gitlab/tests/{urls,commands}.spec.ts`,
//! with the test word splitter of the forge-github tests in place of the shell tokenizer.

use super::commands::{glab_commands, select};
use super::uri::{decode_uri_component, encode_uri_component};
use super::urls::*;
use crate::experimental::forge_github::commands::Selection;
use crate::experimental::forge_github::tests::split;
use crate::experimental::forge_session::commands::{arguments_of, simple_of};

fn loc(host: &str, owner: &str, name: &str) -> Location {
    Location {
        host: host.into(),
        owner: owner.into(),
        name: name.into(),
    }
}

#[test]
fn parses_remote_urls() {
    for (url, expected) in [
        (
            "https://gitlab.com/group/app.git",
            loc("gitlab.com", "group", "app"),
        ),
        (
            "https://user@GitLab.Example.test:8443/group/sub/app/",
            loc("gitlab.example.test:8443", "group/sub", "app"),
        ),
        (
            "ssh://git@gitlab.example.test:8022/group/sub/app.git",
            loc("gitlab.example.test", "group/sub", "app"),
        ),
        (
            "git://gitlab.example.test/group/app",
            loc("gitlab.example.test", "group", "app"),
        ),
        (
            "git@gitlab.example.test:group/sub/app.git",
            loc("gitlab.example.test", "group/sub", "app"),
        ),
    ] {
        assert_eq!(parse_remote_url(url), Some(expected), "{url}");
    }
    for url in [
        "/local/repo",
        "https://gitlab.com/app",
        "https://gitlab.com/group/../app",
        "git@gitlab.com:group/a b",
        "file:///srv/app.git",
    ] {
        assert_eq!(parse_remote_url(url), None, "{url}");
    }
}

#[test]
fn parses_page_urls() {
    assert_eq!(
        parse_merge_request_url("https://GitLab.example.test/group/sub/app/-/merge_requests/12/diffs?view=inline#note_1"),
        Some((loc("gitlab.example.test", "group/sub", "app"), 12))
    );
    assert_eq!(
        parse_merge_request_url("https://gitlab.com/group/app/-/merge_requests/3"),
        Some((loc("gitlab.com", "group", "app"), 3))
    );
    for url in [
        "https://gitlab.com/group/app/merge_requests/3",
        "https://gitlab.com/app/-/merge_requests/3",
        "https://gitlab.com/group/app/-/merge_requests/0",
        "https://gitlab.com/group/app/-/merge_requests/99999999999999999999",
        "https://gitlab.com/group/app/-/issues/3",
    ] {
        assert_eq!(parse_merge_request_url(url), None, "{url}");
    }
    assert_eq!(
        parse_issue_url("https://gitlab.com/group/app/-/issues/7"),
        Some((loc("gitlab.com", "group", "app"), 7.0))
    );
    assert_eq!(
        parse_issue_url("https://gitlab.com/group/sub/app/-/work_items/8#note"),
        Some((loc("gitlab.com", "group/sub", "app"), 8.0))
    );
    assert_eq!(parse_issue_url("https://gitlab.com/app/-/issues/7"), None);
    assert_eq!(
        parse_issue_url("https://gitlab.com/group/app/issues/7"),
        None
    );
}

#[test]
fn checks_and_encodes_project_paths() {
    assert_eq!(
        checked_project("group/sub", "app", 4.0).unwrap(),
        "group/sub/app"
    );
    assert_eq!(
        merge_request_path("group/sub", "app", 4.0).unwrap(),
        "projects/group%2Fsub%2Fapp/merge_requests/4"
    );
    assert_eq!(
        checked_project("group/..", "app", 1.0).unwrap_err(),
        "forge-gitlab: invalid project \"group/../app\""
    );
    assert_eq!(
        checked_project("group/sub", "a b", 1.0).unwrap_err(),
        "forge-gitlab: invalid project \"group/sub/a b\""
    );
    assert_eq!(
        checked_project("group/sub", "app", 0.0).unwrap_err(),
        "forge-gitlab: invalid merge request number 0"
    );
    assert_eq!(
        checked_project("group/sub", "app", 1.5).unwrap_err(),
        "forge-gitlab: invalid merge request number 1.5"
    );
    assert_eq!(encoded_path("docs/a b/#1.md"), "docs/a%20b/%231.md");
    assert_eq!(encode_uri_component("é/!*'()~"), "%C3%A9%2F!*'()~");
    assert_eq!(
        decode_uri_component("group%2Fsub%2Fapp").as_deref(),
        Some("group/sub/app")
    );
    assert_eq!(decode_uri_component("group%E0%2Fapp"), None);
    assert_eq!(decode_uri_component("%C3%A9%zz"), None);
}

fn named(line: &str) -> Option<Selection> {
    let simple = simple_of(&split(line), true)?;
    let args = arguments_of(&simple.words, &glab_commands())?;
    select(&args)
}

fn argv(text: &str) -> Selection {
    Selection::Lookup(text.split(' ').map(str::to_string).collect())
}

#[test]
fn names_merge_requests() {
    let url = "https://gitlab.example/group/sub/demo/-/merge_requests/42";
    for command in [
        format!("glab mr view {url}"),
        format!("glab mr checkout '{url}/diffs?view=inline'"),
        format!("glab mr update '{url}#note_7' --ready --label bug"),
        "glab mr view 42 -R https://gitlab.example/group/sub/demo".into(),
        "glab mr view 42 --repo=https://gitlab.example/group/sub/demo.git -F json".into(),
        "glab mr checkout -Rhttps://gitlab.example/group/sub/demo/ 42 --branch review".into(),
        "glab mr update 42 --title \"Fix it\" --draft -R https://gitlab.example/group/sub/demo"
            .into(),
    ] {
        assert_eq!(
            named(&command),
            Some(Selection::Url(url.into())),
            "{command}"
        );
    }
    assert_eq!(
        named("glab mr view 3 -R http://gitlab.local:8080/team/app"),
        Some(Selection::Url(
            "http://gitlab.local:8080/team/app/-/merge_requests/3".into()
        ))
    );
    assert_eq!(
        named("glab mr view 42 -R group/sub/demo --comments 2>&1 | tail -40"),
        Some(argv(
            "glab mr view 42 --repo group/sub/demo --output json --jq .web_url"
        ))
    );
    assert_eq!(
        named("glab mr view 42 -R https://gitlab.example/group/../demo"),
        Some(argv("glab mr view 42 --repo https://gitlab.example/group/../demo --output json --jq .web_url"))
    );
    for command in [
        "glab mr view 42",
        "glab mr view feature-branch -R group/demo",
        "glab mr view 1 2 -R group/demo",
        "glab mr view 42 --unknown -R group/demo",
        "glab mr list -R group/demo",
        "glab mr view https://gitlab.example/group/demo/-/issues/42",
    ] {
        assert_eq!(named(command), None, "{command}");
    }
}

#[test]
fn names_merge_requests_of_api_paths() {
    let merge = |host: &str, n: u32| {
        Selection::Url(format!(
            "https://{host}/LegGasai/jyc-test/-/merge_requests/{n}"
        ))
    };
    for (command, url) in [
        ("glab api --hostname gitlab.deepseek.com \"projects/LegGasai%2Fjyc-test/merge_requests/3\" 2>&1 | head -c 6000", merge("gitlab.deepseek.com", 3)),
        ("glab api --hostname gitlab.deepseek.com projects/LegGasai%2Fjyc-test/merge_requests/3/changes", merge("gitlab.deepseek.com", 3)),
        ("glab api '/api/v4/projects/LegGasai%2Fjyc-test/merge_requests/4/notes?per_page=100' --hostname=gitlab.example --paginate", merge("gitlab.example", 4)),
        ("glab api -X POST -f body=LGTM -H \"Accept: application/json\" --hostname gitlab.example projects/LegGasai%2Fjyc-test/merge_requests/5/notes", merge("gitlab.example", 5)),
        ("glab api https://gitlab.example:8443/api/v4/projects/LegGasai%2Fjyc-test/merge_requests/6", merge("gitlab.example:8443", 6)),
    ] {
        assert_eq!(named(command), Some(url), "{command}");
    }
    assert_eq!(
        named("glab api projects/group%2Fsub%2Fapp/merge_requests/7"),
        Some(argv(
            "glab mr view 7 --repo group/sub/app --output json --jq .web_url"
        ))
    );
    assert_eq!(
        named("glab api projects/:fullpath/merge_requests/7/diffs"),
        Some(argv("glab mr view 7 --output json --jq .web_url"))
    );
    for command in [
        "glab api --hostname gitlab.example projects/group%2Fapp/merge_requests",
        "glab api --hostname gitlab.example projects/1680/merge_requests/3",
        "glab api --hostname gitlab.example projects/group%E0%2Fapp/merge_requests/3",
        "glab api --hostname gitlab.example projects/group%2F..%2Fapp/merge_requests/3",
        "glab api --hostname https://gitlab.example projects/group%2Fapp/merge_requests/3",
        "glab api --hostname gitlab.example projects/group%2Fapp/issues/3",
        "glab api --hostname gitlab.example projects/group%2Fapp/merge_requests/99999999999999999999",
        "glab api --bogus projects/group%2Fapp/merge_requests/3",
        "glab api graphql -f query=x",
        "glab api projects/group%2Fapp/merge_requests/3 projects/group%2Fapp/merge_requests/4",
    ] {
        assert_eq!(named(command), None, "{command}");
    }
}
