//! The `gh` command rule and its `select` (`packages/experimental/forge-github/src/commands.ts`).

use super::super::forge_session::commands::{
    CommandKind, ForgeCommandArguments, ForgeCommandGroup, ForgeCommandRule,
};
use super::urls::{digits_safe, ANY, NOT_SPACE};
use regex::Regex;
use std::collections::HashMap;
use std::sync::OnceLock;

/// What `select` returns (`ForgeCommandSelection`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Selection {
    Url(String),
    Lookup(Vec<String>),
}

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|w| w.to_string()).collect()
}

/// `GH_COMMANDS` without its `select`, which is [`select`].
pub fn gh_commands() -> ForgeCommandRule {
    ForgeCommandRule {
        id: "gh".into(),
        version: 2.0,
        executable: "gh".into(),
        creates: vec![words(&["pr", "create"]), words(&["pr", "new"])],
        references: ForgeCommandGroup {
            subcommands: vec![
                words(&["pr", "view"]),
                words(&["pr", "edit"]),
                words(&["pr", "checkout"]),
            ],
            value_options: words(&[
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
            ]),
            flag_options: words(&[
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
            ]),
            flag_options: words(&[
                "--include",
                "-i",
                "--paginate",
                "--slurp",
                "--silent",
                "--verbose",
                "--allow-escape-sequences",
            ]),
        },
        change_request_path: r"\/pull\/\d+".into(),
        url_members: words(&["url"]),
    }
}

fn re(cell: &'static OnceLock<Regex>, pattern: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(pattern).expect("static pattern"))
}

fn repository_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    re(
        &R,
        r"^(?:([A-Za-z0-9.-]+(?::[0-9]+)?)/)?([A-Za-z0-9_-]+)/([A-Za-z0-9_.-]+)$",
    )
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

/// `select` of `GH_COMMANDS`.
pub fn select(
    command: &ForgeCommandArguments,
    environment: &HashMap<String, String>,
) -> Option<Selection> {
    match command.kind {
        CommandKind::ApiRequest => select_api(command, environment),
        CommandKind::Reference => select_pull_request(command, environment),
    }
}

fn is_selector(selector: &str) -> bool {
    let b = selector.as_bytes();
    !b.is_empty() && (b'1'..=b'9').contains(&b[0]) && b.iter().all(u8::is_ascii_digit)
}

fn select_pull_request(
    command: &ForgeCommandArguments,
    environment: &HashMap<String, String>,
) -> Option<Selection> {
    static PULL_URL: OnceLock<Regex> = OnceLock::new();
    let [selector] = command.operands.as_slice() else {
        return None;
    };
    let pull = re(
        &PULL_URL,
        &format!(
            r"^(https?://{s}+/{s}+/{s}+/pull/[1-9][0-9]*)(?:[/?#]{ANY}*)?$",
            s = NOT_SPACE.replace("[^", "[^/")
        ),
    );
    if let Some(c) = pull.captures(selector) {
        return Some(Selection::Url(c[1].to_string()));
    }
    let repository = last_value(&command.values, &["--repo", "-R"]);
    if !is_selector(selector) || digits_safe(selector).is_none() {
        return None;
    }
    let repository = repository?;
    let stripped = repository
        .strip_prefix("https://")
        .or_else(|| repository.strip_prefix("http://"))
        .unwrap_or(repository);
    let stripped = stripped.strip_suffix(".git").unwrap_or(stripped);
    let c = repository_re().captures(stripped)?;
    if &c[3] == "." || &c[3] == ".." {
        return None;
    }
    let (owner, name) = (&c[2], &c[3]);
    let host = c
        .get(1)
        .map(|m| m.as_str().to_string())
        .or_else(|| environment.get("GH_HOST").cloned());
    if let Some(host) = host.filter(|h| host_ok(h)) {
        return Some(Selection::Url(format!(
            "https://{host}/{owner}/{name}/pull/{selector}"
        )));
    }
    Some(Selection::Lookup(lookup(selector, Some(repository))))
}

fn select_api(
    command: &ForgeCommandArguments,
    environment: &HashMap<String, String>,
) -> Option<Selection> {
    static API_PULL: OnceLock<Regex> = OnceLock::new();
    let [endpoint] = command.operands.as_slice() else {
        return None;
    };
    let seg = NOT_SPACE.replace("[^", "[^/?#");
    let api = re(
        &API_PULL,
        &format!(r"^/?repos/({seg}+)/({seg}+)/pulls/([1-9][0-9]*)(?:[/?#]{ANY}*)?$"),
    );
    let c = api.captures(endpoint)?;
    let (owner, name, number) = (&c[1], &c[2], &c[3]);
    digits_safe(number)?;
    let pair = format!("{owner}/{name}");
    if pair == "{owner}/{repo}" || pair == ":owner/:repo" {
        return Some(Selection::Lookup(lookup(number, None)));
    }
    repository_re().captures(&pair)?;
    if name == "." || name == ".." {
        return None;
    }
    let host = last_value(&command.values, &["--hostname"])
        .map(str::to_string)
        .or_else(|| environment.get("GH_HOST").cloned());
    match host {
        None => Some(Selection::Lookup(lookup(number, Some(&pair)))),
        Some(host) if host_ok(&host) => Some(Selection::Url(format!(
            "https://{host}/{owner}/{name}/pull/{number}"
        ))),
        Some(_) => None,
    }
}

/// `gh pr view <number> [--repo <repository>] --json url --jq .url`.
fn lookup(number: &str, repository: Option<&str>) -> Vec<String> {
    let mut argv = words(&["gh", "pr", "view", number]);
    if let Some(repository) = repository {
        argv.extend(words(&["--repo", repository]));
    }
    argv.extend(words(&["--json", "url", "--jq", ".url"]));
    argv
}
