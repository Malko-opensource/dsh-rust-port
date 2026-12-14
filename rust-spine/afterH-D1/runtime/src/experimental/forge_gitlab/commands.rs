//! The `glab` command rule and its `select` (`packages/experimental/forge-gitlab/src/commands.ts`).

use super::super::forge_github::commands::Selection;
use super::super::forge_github::urls::{digits_safe, ANY, NOT_SPACE};
use super::super::forge_session::commands::{
    CommandKind, ForgeCommandArguments, ForgeCommandGroup, ForgeCommandRule,
};
use super::uri::decode_uri_component;
use regex::Regex;
use std::sync::OnceLock;

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|w| w.to_string()).collect()
}

/// `GLAB_COMMANDS` without its `select`, which is [`select`].
pub fn glab_commands() -> ForgeCommandRule {
    ForgeCommandRule {
        id: "glab".into(),
        version: 2.0,
        executable: "glab".into(),
        creates: vec![words(&["mr", "create"]), words(&["mr", "new"])],
        references: ForgeCommandGroup {
            subcommands: vec![
                words(&["mr", "view"]),
                words(&["mr", "update"]),
                words(&["mr", "checkout"]),
            ],
            value_options: words(&[
                "--repo",
                "-R",
                "--jq",
                "--output",
                "-F",
                "--page",
                "-p",
                "--per-page",
                "-P",
                "--assignee",
                "-a",
                "--description",
                "-d",
                "--label",
                "-l",
                "--milestone",
                "-m",
                "--reviewer",
                "--target-branch",
                "--title",
                "-t",
                "--unlabel",
                "-u",
                "--branch",
                "-b",
                "--set-upstream-to",
            ]),
            flag_options: words(&[
                "--comments",
                "-c",
                "--resolved",
                "--system-logs",
                "-s",
                "--unresolved",
                "--web",
                "-w",
                "--draft",
                "--fill",
                "-f",
                "--fill-commit-body",
                "--lock-discussion",
                "--ready",
                "-r",
                "--remove-source-branch",
                "--squash-before-merge",
                "--unassign",
                "--unlock-discussion",
                "--wip",
                "--yes",
                "-y",
                "--force",
            ]),
        },
        api_requests: ForgeCommandGroup {
            subcommands: vec![words(&["api"])],
            value_options: words(&[
                "--hostname",
                "--method",
                "-X",
                "--field",
                "-F",
                "--raw-field",
                "-f",
                "--form",
                "--header",
                "-H",
                "--input",
                "--output",
            ]),
            flag_options: words(&["--include", "-i", "--paginate", "--silent"]),
        },
        change_request_path: r"\/-\/merge_requests\/\d+".into(),
        url_members: words(&["web_url"]),
    }
}

fn re(cell: &'static OnceLock<Regex>, pattern: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(pattern).expect("static pattern"))
}

const W: &str = "0-9A-Za-z_";

fn dot_segment(text: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    re(&R, r"/(?:\.{1,2}|-)(?:/|$)").is_match(text)
}

fn host_ok(host: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    re(&R, r"^[A-Za-z0-9.-]+(?::[0-9]+)?$").is_match(host)
}

fn last_value<'a>(values: &'a [(String, String)], options: &[&str]) -> Option<&'a str> {
    values
        .iter()
        .rev()
        .find(|(o, _)| options.contains(&o.as_str()))
        .map(|(_, v)| v.as_str())
}

/// `select` of `GLAB_COMMANDS`.
pub fn select(command: &ForgeCommandArguments) -> Option<Selection> {
    match command.kind {
        CommandKind::ApiRequest => select_api(command),
        CommandKind::Reference => select_merge_request(command),
    }
}

fn select_merge_request(command: &ForgeCommandArguments) -> Option<Selection> {
    static MR_URL: OnceLock<Regex> = OnceLock::new();
    static PROJECT_URL: OnceLock<Regex> = OnceLock::new();
    let [selector] = command.operands.as_slice() else {
        return None;
    };
    let seg = NOT_SPACE.replace("[^", "[^/");
    let mr = re(
        &MR_URL,
        &format!(r"^(https?://{seg}+/(?:{seg}+/)+-/merge_requests/[1-9][0-9]*)(?:[/?#]{ANY}*)?$"),
    );
    if let Some(c) = mr.captures(selector) {
        return Some(Selection::Url(c[1].to_string()));
    }
    let repository = last_value(&command.values, &["--repo", "-R"]);
    let b = selector.as_bytes();
    let numeric =
        !b.is_empty() && (b'1'..=b'9').contains(&b[0]) && b.iter().all(u8::is_ascii_digit);
    if !numeric || digits_safe(selector).is_none() {
        return None;
    }
    let repository = repository?;
    let project = re(
        &PROJECT_URL,
        &format!(
            r"^((?i-u:https?)://[A-Za-z0-9.-]+(?::[0-9]+)?)/((?:[{W}.-]+/)+[{W}.-]+?)(?i-u:\.git)?/?$"
        ),
    );
    if let Some(c) = project.captures(repository) {
        if !dot_segment(repository) {
            return Some(Selection::Url(format!(
                "{}/{}/-/merge_requests/{selector}",
                &c[1], &c[2]
            )));
        }
    }
    Some(Selection::Lookup(lookup(selector, Some(repository))))
}

fn select_api(command: &ForgeCommandArguments) -> Option<Selection> {
    static API: OnceLock<Regex> = OnceLock::new();
    static PROJECT_PATH: OnceLock<Regex> = OnceLock::new();
    let [endpoint] = command.operands.as_slice() else {
        return None;
    };
    let host_seg = NOT_SPACE.replace("[^", "[^/?#");
    let api = re(
        &API,
        &format!(
            r"^(?:https?://({host_seg}+)/api/v4/|/?(?:api/v4/)?)projects/({host_seg}+)/merge_requests/([1-9][0-9]*)(?:[/?#]{ANY}*)?$"
        ),
    );
    let c = api.captures(endpoint)?;
    let url_host = c.get(1).map(|m| m.as_str().to_string());
    let (encoded, iid) = (&c[2], &c[3]);
    digits_safe(iid)?;
    if encoded == ":fullpath" || encoded == ":id" {
        return Some(Selection::Lookup(lookup(iid, None)));
    }
    let path = decode_uri_component(encoded)?;
    if !re(&PROJECT_PATH, &format!(r"^[{W}.-]+(?:/[{W}.-]+)+$")).is_match(&path)
        || dot_segment(&format!("/{path}"))
    {
        return None;
    }
    let host =
        url_host.or_else(|| last_value(&command.values, &["--hostname"]).map(str::to_string));
    match host {
        None => Some(Selection::Lookup(lookup(iid, Some(&path)))),
        Some(host) if host_ok(&host) => Some(Selection::Url(format!(
            "https://{host}/{path}/-/merge_requests/{iid}"
        ))),
        Some(_) => None,
    }
}

/// `glab mr view <n> [--repo <repository>] --output json --jq .web_url`.
fn lookup(number: &str, repository: Option<&str>) -> Vec<String> {
    let mut argv = words(&["glab", "mr", "view", number]);
    if let Some(repository) = repository {
        argv.extend(words(&["--repo", repository]));
    }
    argv.extend(words(&["--output", "json", "--jq", ".web_url"]));
    argv
}
