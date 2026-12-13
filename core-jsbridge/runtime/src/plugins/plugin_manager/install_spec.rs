//! packages/boot/plugin-manager/src/install-spec.ts: which of pnpm's spec
//! forms an install spec takes, the repository directory of a Git spec pinned
//! to a commit, and the spec `pnpm add` accepts for a saved dependency.
use regex::Regex;
use std::sync::LazyLock;

/// One spec read into its form (`ParsedInstallSpec`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParsedInstallSpec {
    Registry { spec: String, name: String, range: Option<String> },
    Path { spec: String, path: String },
    Tarball { spec: String, path: Option<String>, host: Option<String> },
    Git { spec: String, host: String },
}

impl ParsedInstallSpec {
    pub fn spec(&self) -> &str {
        match self {
            Self::Registry { spec, .. } | Self::Path { spec, .. } | Self::Tarball { spec, .. } | Self::Git { spec, .. } => spec,
        }
    }
    /// `InstallSpecKind`.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Registry { .. } => "registry",
            Self::Path { .. } => "path",
            Self::Tarball { .. } => "tarball",
            Self::Git { .. } => "git",
        }
    }
    /// The host a git spec or tarball URL is fetched from.
    pub fn host(&self) -> Option<&str> {
        match self {
            Self::Git { host, .. } => Some(host),
            Self::Tarball { host, .. } => host.as_deref(),
            _ => None,
        }
    }
}

/// Why a spec was refused (`InvalidInstallSpecError`); `Url` is the
/// `TypeError` a malformed URL throws, which is not a refusal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpecError {
    Invalid { spec: String, reason: String },
    Url(String),
}

impl SpecError {
    /// `error.message`.
    pub fn message(&self) -> String {
        match self {
            Self::Invalid { spec, reason } => format!("plugin-manager: {reason}: {spec}"),
            Self::Url(message) => message.clone(),
        }
    }
}

impl std::fmt::Display for SpecError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message())
    }
}

fn invalid(spec: &str, reason: &str) -> SpecError {
    SpecError::Invalid { spec: spec.to_owned(), reason: reason.to_owned() }
}

fn re(pattern: &str) -> Regex {
    Regex::new(pattern).expect("static pattern")
}

static GIT_SHORTHAND: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^(?:github|gitlab|bitbucket|gist):"));
static GIT_URL: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^git(?:\+[a-z]+)?://|^git@[^:]+:"));
static HOSTED_REPOSITORY_URL: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)^https?://[^/]+/[^/]+/[^/#]+(?:\.git)?(?:#.*)?$"));
static TARBALL_SPEC: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\.(?:tgz|tar\.gz)(?:#.*)?$"));
/// An npm package name (also `isPluginPackageName` of grammar.ts).
pub(crate) static PACKAGE_NAME: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(?:@[a-z0-9][a-z0-9._~-]*/)?[a-z0-9][a-z0-9._~-]*$"));
const PACKAGE_NAME_MAX_LENGTH: usize = 214;
const GIT_SHORTHAND_HOSTS: [(&str, &str); 4] =
    [("github", "github.com"), ("gitlab", "gitlab.com"), ("bitbucket", "bitbucket.org"), ("gist", "gist.github.com")];

fn shorthand_host(name: &str) -> Option<&'static str> {
    GIT_SHORTHAND_HOSTS.iter().find(|(key, _)| *key == name).map(|(_, host)| *host)
}

/// JavaScript `String.prototype.trim`.
pub(crate) fn js_trim(text: &str) -> &str {
    text.trim_matches(crate::npm_semver::whitespace)
}

/// Node `path.isAbsolute` on the running platform.
pub(crate) fn node_is_absolute(path: &str) -> bool {
    if cfg!(windows) {
        let bytes = path.as_bytes();
        path.starts_with(['/', '\\'])
            || (bytes.len() > 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && matches!(bytes[2], b'/' | b'\\'))
    } else {
        path.starts_with('/')
    }
}

/// WHATWG `new URL(text).host`.
pub(crate) fn url_host(text: &str) -> Result<String, SpecError> {
    let url = url::Url::parse(text).map_err(|_| SpecError::Url("Invalid URL".into()))?;
    let host = url.host_str().unwrap_or_default().to_owned();
    Ok(match url.port() {
        Some(port) => format!("{host}:{port}"),
        None => host,
    })
}

fn git_host(spec: &str) -> Result<String, SpecError> {
    static SHORT: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^([a-z]+):"));
    static SCP: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^git@([^:]+):"));
    if let Some(host) = SHORT.captures(spec).and_then(|caps| shorthand_host(&caps[1].to_lowercase())) {
        return Ok(host.to_owned());
    }
    if let Some(caps) = SCP.captures(spec) {
        return Ok(caps[1].to_lowercase());
    }
    url_host(&strip_git_plus(spec))
}

fn strip_git_plus(spec: &str) -> String {
    static GIT_PLUS: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^git\+"));
    GIT_PLUS.replace(spec, "").into_owned()
}

/// `parseInstallSpec(raw)`.
pub fn parse_install_spec(raw: &str) -> Result<ParsedInstallSpec, SpecError> {
    static LOCAL_PREFIX: LazyLock<Regex> = LazyLock::new(|| re(r"^(?:file|link):"));
    static RELATIVE: LazyLock<Regex> = LazyLock::new(|| re(r"^\.{1,2}(?:[\\/]|$)"));
    static HTTP: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^https?://"));
    let spec = js_trim(raw);
    if spec.is_empty() {
        return Err(invalid(spec, "the package spec must not be empty"));
    }
    let path = LOCAL_PREFIX.replace(spec, "");
    if path != spec || node_is_absolute(&path) {
        if !node_is_absolute(&path) {
            return Err(invalid(spec, "a local path must be absolute"));
        }
        let path = path.into_owned();
        return Ok(if TARBALL_SPEC.is_match(&path) {
            ParsedInstallSpec::Tarball { spec: spec.into(), path: Some(path), host: None }
        } else {
            ParsedInstallSpec::Path { spec: spec.into(), path }
        });
    }
    if RELATIVE.is_match(spec) {
        return Err(invalid(spec, "a local path must be absolute"));
    }
    let git = GIT_SHORTHAND.is_match(spec) || GIT_URL.is_match(spec) || HOSTED_REPOSITORY_URL.is_match(spec);
    if git && !TARBALL_SPEC.is_match(spec) {
        return Ok(ParsedInstallSpec::Git { spec: spec.into(), host: git_host(spec)? });
    }
    if HTTP.is_match(spec) {
        if TARBALL_SPEC.is_match(spec) {
            return Ok(ParsedInstallSpec::Tarball { spec: spec.into(), path: None, host: Some(url_host(spec)?) });
        }
        return Err(invalid(spec, "a URL must point at a git repository or a tarball"));
    }
    // `spec.indexOf('@', 1)`: an `@` after the first character.
    let first = spec.chars().next().map_or(0, char::len_utf8);
    let at = spec[first..].find('@').map(|index| index + first);
    let (name, range) = match at {
        Some(at) => (&spec[..at], Some(&spec[at + 1..])),
        None => (spec, None),
    };
    if name.encode_utf16().count() > PACKAGE_NAME_MAX_LENGTH || !PACKAGE_NAME.is_match(name) {
        return Err(invalid(spec, "not a package name the registry accepts"));
    }
    if range == Some("") {
        return Err(invalid(spec, "a version after @ must not be empty"));
    }
    Ok(ParsedInstallSpec::Registry { spec: spec.into(), name: name.into(), range: range.map(str::to_owned) })
}

/// `pinnedGitOrigin(spec)`.
pub fn pinned_git_origin(spec: &str) -> Option<String> {
    static FULL_COMMIT: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^[0-9a-f]{40}$"));
    static SHORTHAND: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^(github|gitlab|bitbucket|gist):"));
    static SCHEME: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^[a-z][a-z0-9+.-]*://"));
    static USER: LazyLock<Regex> = LazyLock::new(|| re(r"^[^@/]+@"));
    static SCP_PATH: LazyLock<Regex> = LazyLock::new(|| re(r"^([^/:]+):"));
    static TRAILING: LazyLock<Regex> = LazyLock::new(|| re(r"/+$"));
    static DOT_GIT: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\.git$"));
    static HOST: LazyLock<Regex> = LazyLock::new(|| re(r"^[^/]+"));
    static EDGE_SLASHES: LazyLock<Regex> = LazyLock::new(|| re(r"^/+|/+$"));
    let parsed = match parse_install_spec(spec) {
        Ok(parsed) => parsed,
        Err(SpecError::Invalid { .. }) => return None,
        // parseInstallSpec throws nothing but its own refusal for a spec it reads as Git.
        Err(SpecError::Url(_)) => return None,
    };
    let ParsedInstallSpec::Git { spec, .. } = parsed else { return None };
    let hash = spec.find('#')?;
    let parameters: Vec<&str> = spec[hash + 1..].split('&').collect();
    let paths: Vec<&str> = parameters.iter().copied().filter(|part| part.starts_with("path:")).collect();
    let others: Vec<&str> = parameters.iter().copied().filter(|part| !part.starts_with("path:")).collect();
    if paths.len() > 1 || others.len() != 1 || !FULL_COMMIT.is_match(&others.concat()) {
        return None;
    }
    let path = EDGE_SLASHES.replace_all(paths.first().map_or("", |p| &p["path:".len()..]), "").into_owned();
    let location = SHORTHAND
        .replace(&spec[..hash], |caps: &regex::Captures| {
            format!("{}/", shorthand_host(&caps[1].to_lowercase()).unwrap_or_default())
        })
        .into_owned();
    let location = strip_git_plus(&location);
    let location = SCHEME.replace(&location, "").into_owned();
    let location = USER.replace(&location, "").into_owned();
    // `^([^/:]+):(?!\d)` → `$1/`.
    let location = match SCP_PATH.find(&location) {
        Some(m) if !location[m.end()..].starts_with(|c: char| c.is_ascii_digit()) => {
            format!("{}/{}", &location[..m.end() - 1], &location[m.end()..])
        }
        _ => location,
    };
    let location = TRAILING.replace(&location, "").into_owned();
    let location = DOT_GIT.replace(&location, "").into_owned();
    let location = HOST.replace(&location, |caps: &regex::Captures| caps[0].to_lowercase()).into_owned();
    Some(format!("{location}#{path}"))
}

/// The user information of an http(s) URL (`HTTP_USER_INFO`).
pub(crate) static HTTP_USER_INFO: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^((?:git\+)?https?://)[^/]*@"));

/// Remove the user information of an http(s) URL (`replace(HTTP_USER_INFO, '$1')`).
pub(crate) fn strip_user_info(text: &str) -> String {
    HTTP_USER_INFO.replace(text, "$1").into_owned()
}

fn non_registry_value(recorded: &str) -> bool {
    static PROTOCOL: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^[a-z][a-z0-9+.-]*:"));
    static REGISTRY_PROTOCOL: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^(?:npm|jsr|workspace|catalog):"));
    static SCP_LIKE: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^[^@/:\s]+@[^:/\s]+:"));
    (PROTOCOL.is_match(recorded) && !REGISTRY_PROTOCOL.is_match(recorded)) || SCP_LIKE.is_match(recorded)
}

/// Node `path.resolve(base, path)` (both strings).
pub(crate) fn node_resolve(base: &str, path: &str) -> String {
    let joined = if node_is_absolute(path) { path.to_owned() } else { format!("{base}/{path}") };
    let absolute = node_is_absolute(&joined);
    let mut parts: Vec<&str> = Vec::new();
    let separators: &[char] = if cfg!(windows) { &['/', '\\'] } else { &['/'] };
    let mut segments = joined.split(separators).peekable();
    let mut prefix = String::new();
    if cfg!(windows) {
        if let Some(first) = segments.peek() {
            if first.len() == 2 && first.ends_with(':') {
                prefix = format!("{first}\\");
                segments.next();
            }
        }
    }
    for segment in segments {
        match segment {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    let sep = if cfg!(windows) { "\\" } else { "/" };
    if !prefix.is_empty() {
        return format!("{prefix}{}", parts.join(sep));
    }
    format!("{}{}", if absolute { sep } else { "" }, parts.join(sep))
}

/// The home directory (`os.homedir()`).
pub(crate) fn home_dir() -> String {
    std::env::home_dir().map(|home| home.to_string_lossy().into_owned()).unwrap_or_default()
}

/// `dependencySpec(name, recorded, profileDir, packageName)`.
pub fn dependency_spec(name: &str, recorded: &str, profile_dir: &str, package_name: Option<&str>) -> String {
    static TILDE: LazyLock<Regex> = LazyLock::new(|| re(r"^~($|[\\/])"));
    let package_name = package_name.unwrap_or(name);
    let local = ["file:", "link:"].iter().find(|prefix| recorded.starts_with(**prefix));
    let spec = if let Some(prefix) = local {
        let rest = &recorded[prefix.len()..];
        let path = TILDE.replace(rest, |caps: &regex::Captures| format!("{}{}", home_dir(), &caps[1]));
        format!("{prefix}{}", node_resolve(profile_dir, &path))
    } else if non_registry_value(recorded) {
        strip_user_info(recorded)
    } else {
        return format!("{name}@{recorded}");
    };
    if package_name == name {
        spec
    } else {
        format!("{name}@{spec}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registry(spec: &str, name: &str, range: Option<&str>) -> ParsedInstallSpec {
        ParsedInstallSpec::Registry { spec: spec.into(), name: name.into(), range: range.map(Into::into) }
    }

    #[test]
    fn reads_registry_names_with_an_optional_range() {
        assert_eq!(parse_install_spec(" dsh-better-sidebar ").unwrap(), registry("dsh-better-sidebar", "dsh-better-sidebar", None));
        assert_eq!(parse_install_spec("@acme/dsh-tool@^1.2").unwrap(), registry("@acme/dsh-tool@^1.2", "@acme/dsh-tool", Some("^1.2")));
        assert_eq!(parse_install_spec("pkg@latest").unwrap(), registry("pkg@latest", "pkg", Some("latest")));
    }

    #[test]
    fn reads_absolute_paths_and_tarballs_on_disk() {
        for (spec, path) in [("/plugins/dsh-x", "/plugins/dsh-x"), ("file:/plugins/dsh-x", "/plugins/dsh-x"), ("link:/plugins/dsh-x", "/plugins/dsh-x")] {
            assert_eq!(parse_install_spec(spec).unwrap(), ParsedInstallSpec::Path { spec: spec.into(), path: path.into() });
        }
        assert_eq!(
            parse_install_spec("/packs/dsh-x-1.0.0.tgz").unwrap(),
            ParsedInstallSpec::Tarball { spec: "/packs/dsh-x-1.0.0.tgz".into(), path: Some("/packs/dsh-x-1.0.0.tgz".into()), host: None }
        );
    }

    #[test]
    fn reads_git_hosts_and_tarball_urls() {
        for (spec, host) in [
            ("github:someone/dsh-plugin", "github.com"),
            ("gitlab:a/b#main", "gitlab.com"),
            ("bitbucket:a/b", "bitbucket.org"),
            ("gist:0123abcd", "gist.github.com"),
            ("git+ssh://git@github.com/a/b.git", "github.com"),
            ("git://host/a/b", "host"),
            ("git@github.com:a/b.git", "github.com"),
            ("https://github.com/a/b", "github.com"),
            ("https://github.com/a/b.git#v1", "github.com"),
            ("git+https://Git.Example.com:8443/a/b.git", "git.example.com:8443"),
        ] {
            assert_eq!(parse_install_spec(spec).unwrap(), ParsedInstallSpec::Git { spec: spec.into(), host: host.into() }, "{spec}");
        }
        assert_eq!(
            parse_install_spec("https://cdn.example.com/x/y/z/dsh-x-1.0.0.tgz").unwrap(),
            ParsedInstallSpec::Tarball {
                spec: "https://cdn.example.com/x/y/z/dsh-x-1.0.0.tgz".into(),
                path: None,
                host: Some("cdn.example.com".into())
            }
        );
    }

    #[test]
    fn refuses_what_neither_the_registry_nor_pnpm_would_take() {
        let refusal = |spec: &str| match parse_install_spec(spec) {
            Err(error @ SpecError::Invalid { .. }) => {
                let SpecError::Invalid { spec: kept, reason } = &error else { unreachable!() };
                assert_eq!(kept, js_trim(spec));
                assert_eq!(error.message(), format!("plugin-manager: {reason}: {}", js_trim(spec)));
                reason.clone()
            }
            other => panic!("{spec} was accepted: {other:?}"),
        };
        assert_eq!(refusal("   "), "the package spec must not be empty");
        assert_eq!(refusal("./dsh-x"), "a local path must be absolute");
        assert_eq!(refusal("../dsh-x"), "a local path must be absolute");
        assert_eq!(refusal("file:./dsh-x"), "a local path must be absolute");
        assert_eq!(refusal("https://example.com/not-a-package"), "a URL must point at a git repository or a tarball");
        assert_eq!(refusal("Dsh-Upper"), "not a package name the registry accepts");
        assert_eq!(refusal(".hidden"), "not a package name the registry accepts");
        assert_eq!(refusal("has space"), "not a package name the registry accepts");
        assert_eq!(refusal(&"a".repeat(215)), "not a package name the registry accepts");
        assert_eq!(refusal("pkg@"), "a version after @ must not be empty");
    }

    const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

    #[test]
    fn pinned_git_origin_reads_the_repository_directory_whatever_form_pnpm_saved() {
        for spec in [
            format!("git+https://GitLab.Example.com/g/plugins.git#{COMMIT}&path:/packages/a"),
            format!("git+ssh://git@gitlab.example.com/g/plugins.git#path:/packages/a/&{}", COMMIT.to_uppercase()),
            format!("git@gitlab.example.com:g/plugins.git/#{COMMIT}&path:packages/a"),
        ] {
            assert_eq!(pinned_git_origin(&spec).as_deref(), Some("gitlab.example.com/g/plugins#packages/a"), "{spec}");
        }
        assert_eq!(
            pinned_git_origin(&format!("github:o/r#{COMMIT}&path:/p")),
            pinned_git_origin(&format!("git+https://github.com/o/r.git#{COMMIT}&path:/p"))
        );
        assert!(pinned_git_origin(&format!("github:o/r#{COMMIT}&path:/p")).is_some());
        assert_eq!(pinned_git_origin(&format!("https://github.com/a/b#{COMMIT}")).as_deref(), Some("github.com/a/b#"));
        assert_eq!(pinned_git_origin(&format!("git+ssh://git@host:2222/a/b.git#{COMMIT}")).as_deref(), Some("host:2222/a/b#"));
    }

    #[test]
    fn pinned_git_origin_reads_nothing_from_other_specs() {
        for spec in [
            String::new(),
            "dsh-x@1.0.0".into(),
            "/plugins/dsh-x".into(),
            "git+https://host/a/b.git".into(),
            "git+https://host/a/b.git#main&path:/a".into(),
            format!("git+https://host/a/b.git#{}", &COMMIT[1..]),
            format!("git+https://host/a/b.git#{COMMIT}&path:/a&path:/b"),
            format!("git+https://host/a/b.git#{COMMIT}&{COMMIT}"),
        ] {
            assert_eq!(pinned_git_origin(&spec), None, "{spec}");
        }
    }

    #[test]
    fn dependency_spec_forms() {
        assert_eq!(dependency_spec("x", "^1.0.0", "/p", None), "x@^1.0.0");
        assert_eq!(dependency_spec("x", "npm:y@1", "/p", None), "x@npm:y@1");
        assert_eq!(dependency_spec("x", "file:../a/./b", "/p/q", None), "file:/p/a/b");
        assert_eq!(dependency_spec("x", "link:/abs", "/p", Some("y")), "x@link:/abs");
        assert_eq!(dependency_spec("x", "git+https://u:t@h.com/a/b.git?q=1#c", "/p", None), "git+https://h.com/a/b.git?q=1#c");
        assert_eq!(dependency_spec("x", "git@github.com:a/b.git", "/p", None), "git@github.com:a/b.git");
        assert_eq!(dependency_spec("x", "file:~/plugins", "/p", None), format!("file:{}/plugins", home_dir()));
    }
}
