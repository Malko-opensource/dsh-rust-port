//! Recognition of shell commands and output that bind change requests to a Session
//! (`packages/experimental/forge-session/src/commands.ts`). Self-contained apart from
//! `regex`, `serde_json`, and the sibling `js_regex`.

use super::js_regex::{is_word, js_trim, translate, JS_SPACE};
use regex::Regex;
use std::sync::OnceLock;

/// Base of the `forgeChangeRequests` state version.
pub const FORGE_CHANGE_REQUESTS_VERSION: u64 = 5;

/// One branch a `git push` output reported as updated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PushedRef {
    pub remote: String,
    pub branch: String,
}

/// One subcommand group of a rule (`ForgeCommandGroup`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ForgeCommandGroup {
    pub subcommands: Vec<Vec<String>>,
    pub value_options: Vec<String>,
    pub flag_options: Vec<String>,
}

/// `reference` or `api-request`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandKind {
    Reference,
    ApiRequest,
}

/// A parsed reference or API request command (`ForgeCommandArguments`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForgeCommandArguments {
    pub kind: CommandKind,
    pub subcommand: Vec<String>,
    pub operands: Vec<String>,
    pub values: Vec<(String, String)>,
}

/// The declarative part of `ForgeCommandRule`; `select` stays with the registrant.
#[derive(Clone, Debug, PartialEq)]
pub struct ForgeCommandRule {
    pub id: String,
    pub version: f64,
    pub executable: String,
    pub creates: Vec<Vec<String>>,
    pub references: ForgeCommandGroup,
    pub api_requests: ForgeCommandGroup,
    pub change_request_path: String,
    pub url_members: Vec<String>,
}

fn re(cell: &'static OnceLock<Regex>, pattern: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(pattern).expect("static pattern"))
}

fn json_string(text: &str) -> String {
    serde_json::to_string(text).expect("string")
}

fn json_list(words: &[String]) -> String {
    serde_json::to_string(words).expect("list")
}

/// `validateRule`: the messages of the original.
pub fn validate_rule(rule: &ForgeCommandRule) -> Result<(), String> {
    static EXECUTABLE: OnceLock<Regex> = OnceLock::new();
    static SUBCOMMAND: OnceLock<Regex> = OnceLock::new();
    static MEMBER: OnceLock<Regex> = OnceLock::new();
    static OPTION: OnceLock<Regex> = OnceLock::new();
    let name = json_string(&rule.id);
    if js_trim(&rule.id).is_empty() {
        return Err("forge-session: a command rule needs an id".into());
    }
    let v = rule.version;
    if !(v.is_finite() && v.trunc() == v && v.abs() <= 9_007_199_254_740_991.0) || v <= 0.0 {
        return Err(format!(
            "forge-session: command rule {name} needs a positive integer version"
        ));
    }
    if !re(&EXECUTABLE, r"^[A-Za-z0-9][0-9A-Za-z_.-]*$").is_match(&rule.executable) {
        return Err(format!(
            "forge-session: command rule {name} names an invalid executable {}",
            json_string(&rule.executable)
        ));
    }
    let subcommand = re(&SUBCOMMAND, r"^[a-z][a-z0-9-]*$");
    let groups = [&rule.references, &rule.api_requests];
    for sequence in rule
        .creates
        .iter()
        .chain(groups.iter().flat_map(|g| g.subcommands.iter()))
    {
        if sequence.is_empty() || !sequence.iter().all(|w| subcommand.is_match(w)) {
            return Err(format!(
                "forge-session: command rule {name} names an invalid subcommand {}",
                json_list(sequence)
            ));
        }
    }
    if rule.creates.len() + groups.iter().map(|g| g.subcommands.len()).sum::<usize>() == 0 {
        return Err(format!(
            "forge-session: command rule {name} names no subcommand"
        ));
    }
    for member in &rule.url_members {
        if !re(&MEMBER, r"^[A-Za-z_][0-9A-Za-z_-]*$").is_match(member) {
            return Err(format!(
                "forge-session: command rule {name} names an invalid JSON member {}",
                json_string(member)
            ));
        }
    }
    let option_re = re(&OPTION, r"^(?:-[A-Za-z0-9]|--[A-Za-z0-9][0-9A-Za-z_-]*)$");
    for group in groups {
        for option in group.value_options.iter().chain(&group.flag_options) {
            if !option_re.is_match(option) {
                return Err(format!(
                    "forge-session: command rule {name} names an invalid option {}",
                    json_string(option)
                ));
            }
            if group.value_options.contains(option) && group.flag_options.contains(option) {
                return Err(format!("forge-session: command rule {name} lists option {option} as both a value option and a flag"));
            }
        }
    }
    if translate(&rule.change_request_path).is_err() {
        return Err(format!(
            "forge-session: command rule {name} has an invalid changeRequestPath"
        ));
    }
    Ok(())
}

/// FNV-1a over UTF-16 code units, unsigned 32-bit (`hash`).
pub fn fnv1a_utf16(text: &str) -> u32 {
    let mut value: u32 = 0x811c_9dc5;
    for unit in text.encode_utf16() {
        value = (value ^ u32::from(unit)).wrapping_mul(0x0100_0193);
    }
    value
}

/// The projection state version of a rule set: `5 * 2^32 + hash(sorted "id@version")`.
pub fn rules_version(rules: &[(String, f64)]) -> u64 {
    let mut pairs: Vec<String> = rules
        .iter()
        .map(|(id, version)| format!("{id}@{}", js_number(*version)))
        .collect();
    // Array.prototype.sort compares UTF-16 code units.
    pairs.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    FORGE_CHANGE_REQUESTS_VERSION * (1u64 << 32) + u64::from(fnv1a_utf16(&pairs.join(",")))
}

fn js_number(value: f64) -> String {
    if value.trunc() == value && value.abs() < 1e21 {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}

/// `parsedIn`: parse the words after the executable against one group.
pub fn parsed_in(
    words: &[String],
    kind: CommandKind,
    group: &ForgeCommandGroup,
) -> Option<ForgeCommandArguments> {
    let mut positional: Vec<String> = Vec::new();
    let mut values: Vec<(String, String)> = Vec::new();
    let mut pending: Option<String> = None;
    let has_value = |o: &str| group.value_options.iter().any(|v| v == o);
    for word in words {
        if let Some(option) = pending.take() {
            values.push((option, word.clone()));
        } else if !word.starts_with('-') || word == "-" {
            positional.push(word.clone());
        } else {
            let split = word.find('=');
            let option = split.map_or(word.as_str(), |i| &word[..i]);
            if has_value(option) {
                match split {
                    None => pending = Some(option.to_string()),
                    Some(i) => values.push((option.to_string(), word[i + 1..].to_string())),
                }
            } else if !word.starts_with("--") && has_value(&utf16_slice(word, 0, 2)) {
                values.push((utf16_slice(word, 0, 2), utf16_from(word, 2)));
            } else if !group.flag_options.iter().any(|f| f == option) {
                return None;
            }
        }
    }
    if pending.is_some() {
        return None;
    }
    let subcommand = group.subcommands.iter().find(|sequence| {
        sequence
            .iter()
            .enumerate()
            .all(|(i, w)| positional.get(i) == Some(w))
    })?;
    Some(ForgeCommandArguments {
        kind,
        subcommand: subcommand.clone(),
        operands: positional[subcommand.len().min(positional.len())..].to_vec(),
        values,
    })
}

fn utf16_slice(text: &str, start: usize, end: usize) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    String::from_utf16_lossy(&units[start.min(units.len())..end.min(units.len())])
}

fn utf16_from(text: &str, start: usize) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    String::from_utf16_lossy(&units[start.min(units.len())..])
}

/// `argumentsOf`: the first group (references, then API requests) that parses.
pub fn arguments_of(words: &[String], rule: &ForgeCommandRule) -> Option<ForgeCommandArguments> {
    parsed_in(words, CommandKind::Reference, &rule.references)
        .or_else(|| parsed_in(words, CommandKind::ApiRequest, &rule.api_requests))
}

/// One simple command (`SimpleCommand`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SimpleCommand {
    pub assignments: Vec<String>,
    pub executable: String,
    pub words: Vec<String>,
    pub standalone: bool,
}

/// `simpleOf` (`src/references.ts`): assignments, executable, and words after an optional `env`.
pub fn simple_of(words: &[String], standalone: bool) -> Option<SimpleCommand> {
    static ASSIGNMENT: OnceLock<Regex> = OnceLock::new();
    let assignment = re(&ASSIGNMENT, r"^[A-Za-z_][A-Za-z0-9_]*=");
    let mut executable = usize::from(words.first().is_some_and(|w| w == "env"));
    let mut assignments = Vec::new();
    for word in &words[executable.min(words.len())..] {
        if !assignment.is_match(word) {
            break;
        }
        assignments.push(word.clone());
        executable += 1;
    }
    let name = words.get(executable)?;
    Some(SimpleCommand {
        assignments,
        executable: name.clone(),
        words: words[executable + 1..].to_vec(),
        standalone,
    })
}

/// One rule's compiled page patterns.
pub struct PageMatcher {
    path: Regex,
    anchored: Regex,
    line: Regex,
    member: Option<Regex>,
}

fn url_char(c: char) -> bool {
    !(super::js_regex::is_js_space(c) || matches!(c, '"' | '\'' | '<' | '>'))
}

impl PageMatcher {
    /// Compile the page patterns of a validated rule.
    pub fn new(rule: &ForgeCommandRule) -> Result<Self, String> {
        let path = translate(&rule.change_request_path)?;
        let page = format!(r#"https?://[^{JS_SPACE}"'<>]+?(?:{path})"#);
        let line = Regex::new(&format!(r"^(?:url:[{JS_SPACE}]+)?({page})/?$"))
            .map_err(|e| e.to_string())?;
        let member = if rule.url_members.is_empty() {
            None
        } else {
            let names: Vec<String> = rule.url_members.iter().map(|m| regex::escape(m)).collect();
            Some(
                Regex::new(&format!(
                    r#""(?:{})"[{JS_SPACE}]*:[{JS_SPACE}]*"({page})/?""#,
                    names.join("|")
                ))
                .map_err(|e| e.to_string())?,
            )
        };
        Ok(Self {
            path: Regex::new(&format!("^(?:{path})$")).map_err(|e| e.to_string())?,
            anchored: Regex::new(&format!("^(?:{path})")).map_err(|e| e.to_string())?,
            line,
            member,
        })
    }

    /// Every page URL anywhere in `text`, as `/\bhttps?:\/\/[^\s"'<>]+?(?:PATH)(?![\w-])/g`
    /// finds them. The lookahead is emulated: at each start the shortest run, then the
    /// longest path match whose next character is not `[\w-]`, is taken.
    pub fn pages(&self, text: &str) -> Vec<String> {
        let mut found = Vec::new();
        let mut at = 0;
        let chars: Vec<(usize, char)> = text.char_indices().collect();
        let mut index = 0;
        while index < chars.len() {
            let (start, _) = chars[index];
            if start < at {
                index += 1;
                continue;
            }
            let before_word = index > 0 && is_word(chars[index - 1].1);
            let rest = &text[start..];
            let scheme = if rest.starts_with("https://") {
                8
            } else if rest.starts_with("http://") {
                7
            } else {
                0
            };
            // `\b` before `h`: the previous character is not a word character.
            if scheme == 0 || before_word {
                index += 1;
                continue;
            }
            if let Some(end) = self.page_end(text, start + scheme) {
                found.push(text[start..end].to_string());
                at = end;
            }
            index += 1;
        }
        found
    }

    fn page_end(&self, text: &str, body: usize) -> Option<usize> {
        // `[^\s"'<>]+?` takes at least one character; the path starts after the shortest run
        // that lets the rest match, as the lazy quantifier tries them.
        let run: Vec<(usize, char)> = text[body..]
            .char_indices()
            .map(|(i, c)| (body + i, c))
            .take_while(|(_, c)| url_char(*c))
            .collect();
        let run_end = run.last().map(|(i, c)| i + c.len_utf8())?;
        let ahead_ok = |end: usize| {
            !text[end..]
                .chars()
                .next()
                .is_some_and(|c| is_word(c) || c == '-')
        };
        for k in 1..=run.len() {
            let q = if k < run.len() { run[k].0 } else { run_end };
            // The match the backtracking engine prefers, then the shorter ones it backs into.
            let Some(preferred) = self.anchored.find(&text[q..]) else {
                continue;
            };
            let preferred = q + preferred.end();
            if ahead_ok(preferred) {
                return Some(preferred);
            }
            let mut end = preferred;
            while end > q {
                end -= 1;
                while !text.is_char_boundary(end) {
                    end -= 1;
                }
                if self.path.is_match(&text[q..end]) && ahead_ok(end) {
                    return Some(end);
                }
            }
        }
        None
    }

    /// The URL of a line that is one page URL, optionally after `url:`.
    pub fn line_url(&self, line: &str) -> Option<String> {
        self.line
            .captures(line)
            .and_then(|c| c.get(1))
            .map(|m| m.as_str().to_string())
    }

    /// The URLs of the rule's JSON members.
    pub fn member_urls(&self, text: &str) -> Vec<String> {
        self.member.as_ref().map_or_else(Vec::new, |member| {
            member
                .captures_iter(text)
                .map(|c| c.get(1).map_or(String::new(), |m| m.as_str().to_string()))
                .collect()
        })
    }
}

fn distinct(urls: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for url in urls {
        if !out.contains(&url) {
            out.push(url);
        }
    }
    out
}

/// `pageUrls`: distinct page URLs of the rules anywhere in text.
pub fn page_urls(text: &str, entries: &[&PageMatcher]) -> Vec<String> {
    distinct(entries.iter().flat_map(|e| e.pages(text)).collect())
}

fn lines(text: &str) -> Vec<&str> {
    text.split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .collect()
}

/// `ownUrls`: a `url:` field or a lone URL line before `--`, then the JSON URL members.
pub fn own_urls(text: &str, entries: &[&PageMatcher]) -> Vec<String> {
    let mut urls = Vec::new();
    for line in lines(text) {
        if line == "--" {
            break;
        }
        for entry in entries {
            if let Some(own) = entry.line_url(js_trim(line)) {
                urls.push(own);
            }
        }
    }
    for entry in entries {
        urls.extend(entry.member_urls(text));
    }
    distinct(urls)
}

/// `lookupUrl` for one rule: whether the whole (trimmed) output is one page URL.
pub fn lookup_url(text: &str, entry: &PageMatcher) -> Option<String> {
    entry.line_url(js_trim(text))
}

/// `commandOf`: the string `command` of raw tool-call arguments.
pub fn command_of(arguments_json: &str) -> Option<String> {
    let parsed: serde_json::Value = serde_json::from_str(arguments_json).ok()?;
    command_in(&parsed)
}

/// `commandIn`: the string `command` of parsed arguments.
pub fn command_in(args: &serde_json::Value) -> Option<String> {
    args.as_object()?
        .get("command")?
        .as_str()
        .map(str::to_string)
}

/// `PUSH_COMMAND.test(command)`: a `git push`, with leading `-C`, `-c`, and long options.
pub fn is_push_command(command: &str) -> bool {
    static PUSH: OnceLock<Regex> = OnceLock::new();
    let s = JS_SPACE;
    re(
        &PUSH,
        &format!(r"(?-u:\b)git(?:[{s}]+(?:-[Cc][{s}]+[^{s}]+|--[0-9A-Za-z_-]+(?:=[^{s}]+)?))*[{s}]+push(?-u:\b)"),
    )
    .is_match(command)
}

/// `pushedBranches`: branches a `git push` output reports as created, updated, forced, or current.
pub fn pushed_branches(text: &str) -> Vec<PushedRef> {
    static TARGET: OnceLock<Regex> = OnceLock::new();
    static REF: OnceLock<Regex> = OnceLock::new();
    let s = JS_SPACE;
    let target = re(&TARGET, &format!(r"^To ([^{s}]+)$"));
    let reference = re(
        &REF,
        &format!(
            r"^ [ +*=] (\[[^\]]+\]|[^{s}]+) +[^{s}]+ -> ([^{s}]+)(?: \([^\n\r\u{{2028}}\u{{2029}}]*\))?$"
        ),
    );
    let mut pushed: Vec<PushedRef> = Vec::new();
    let mut remote: Option<String> = None;
    for line in lines(text) {
        if let Some(c) = target.captures(line) {
            remote = Some(c[1].to_string());
            continue;
        }
        let (Some(remote), Some(c)) = (&remote, reference.captures(line)) else {
            continue;
        };
        if &c[1] == "[new tag]" {
            continue;
        }
        let destination = &c[2];
        let branch = destination
            .strip_prefix("refs/heads/")
            .unwrap_or(destination);
        if branch.starts_with("refs/") {
            continue;
        }
        if !pushed
            .iter()
            .any(|e| &e.remote == remote && e.branch == branch)
        {
            pushed.push(PushedRef {
                remote: remote.clone(),
                branch: branch.to_string(),
            });
        }
    }
    pushed
}

/// `sameChangeRequestUrl`: equal ignoring scheme, case, query, fragment, and trailing slashes.
pub fn same_change_request_url(left: &str, right: &str) -> bool {
    url_identity(left) == url_identity(right)
}

fn url_identity(url: &str) -> String {
    let lower = url.get(..8).map(str::to_ascii_lowercase);
    let rest = if lower.as_deref() == Some("https://") {
        &url[8..]
    } else if url.get(..7).map(str::to_ascii_lowercase).as_deref() == Some("http://") {
        &url[7..]
    } else {
        url
    };
    let rest = rest.find(['?', '#']).map_or(rest, |i| &rest[..i]);
    rest.trim_end_matches('/').to_lowercase()
}
