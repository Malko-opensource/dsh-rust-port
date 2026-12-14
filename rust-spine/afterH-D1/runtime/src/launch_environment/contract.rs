// Generated from the pinned launcher and launch-environment service.
use super::Source;
pub const CONTEXT_KEY: &str = "launchEnvironment";
pub(super) const ORDER: [Source; 3] = [Source::Process, Source::Project, Source::User];
pub(super) const BOOTSTRAP_NAMES: &[&str] = &["PATH", "HOME", "USERPROFILE", "SHELL", "NODE_OPTIONS", "NODE_PATH", "NODE_EXTRA_CA_CERTS", "LD_PRELOAD", "LD_LIBRARY_PATH", "LD_AUDIT", "BASH_ENV", "ENV", "SHELLOPTS", "BASHOPTS", "PERL5OPT", "PERL5LIB", "PYTHONSTARTUP", "PYTHONPATH", "RUBYOPT", "RUBYLIB", "JAVA_TOOL_OPTIONS", "_JAVA_OPTIONS", "JDK_JAVA_OPTIONS", "PYTHONHOME", "GIT_SSH", "GIT_SSH_COMMAND", "GIT_EXTERNAL_DIFF", "GIT_PAGER", "GIT_EDITOR", "GIT_ASKPASS", "SSH_ASKPASS", "GIT_CONFIG_GLOBAL", "GIT_CONFIG_SYSTEM", "GIT_CONFIG_COUNT", "EDITOR", "VISUAL", "PAGER", "BROWSER", "DEEPSEEK_BASE_URL", "DEEPSEEK_SEARCH_BASE_URL", "SSL_CERT_FILE", "SSL_CERT_DIR", "HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY", "NO_PROXY", "REQUESTS_CA_BUNDLE", "CURL_CA_BUNDLE", "NODE_TLS_REJECT_UNAUTHORIZED"];
pub(super) const BOOTSTRAP_PREFIXES: &[&str] = &["DSH_", "XDG_", "DYLD_", "BASH_FUNC_"];
pub(super) const HOME_LAYER_PROXY_NAMES: &[&str] = &["HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY", "NO_PROXY"];
pub(super) const HOME_LAYER_ENDPOINT_NAMES: &[&str] = &["DEEPSEEK_BASE_URL", "DEEPSEEK_SEARCH_BASE_URL"];
pub(super) const SSH_MARKERS: &[&str] = &["SSH_CONNECTION", "SSH_TTY"];
pub(super) fn is_home_route(name: &str) -> bool {
    (HOME_LAYER_PROXY_NAMES.contains(&((name).to_uppercase().as_str()))) || (HOME_LAYER_ENDPOINT_NAMES.contains(&(name)))
}
pub(super) fn is_bootstrap_only(name: &str) -> bool {
    let value_1 = (name).to_uppercase();
    (BOOTSTRAP_NAMES.contains(&(value_1.as_str()))) || (BOOTSTRAP_PREFIXES.iter().any(|prefix| (value_1.as_str()).starts_with(*prefix)))
}
pub(super) fn denied(bin: &str, path: &str, home_file: &str, name: &str, upper: &str, home_route: bool) -> String {
    let remedy = if home_route { format!("export {name}, or put it in {home_file}, which does not travel with a repository") }
        else if HOME_LAYER_ENDPOINT_NAMES.contains(&upper) { format!("spell it {upper}, then export it or put it in {home_file}, which does not travel with a repository") }
        else { format!("export {name} instead of putting it in a .env file") };
    format!("{bin}: {path} sets \"{name}\", which only the launching environment may set (it decides how this process starts, where its code and instructions load from, or how it reaches the network); {remedy}")
}
pub(super) fn read_warning(bin: &str, error: &str) -> String { format!("{bin}: failed to load .env: {error}\n") }
