//! registry.spec.ts.
use super::super::install_spec::parse_install_spec;
use super::*;

const MIRROR: &str = "https://registry.npmmirror.com/";
const CORP: &str = "https://npm.corp.example/";

fn reg(url: &str) -> Registry {
    Some(url.to_owned())
}

fn configured(registry: Registry, fallbacks: &[&str], resolved: Option<&str>) -> PluginRegistries {
    PluginRegistries {
        registry,
        fallback_registries: fallbacks.iter().map(|s| s.to_string()).collect(),
        resolved: resolved.map(Into::into),
    }
}

fn shipped() -> PluginRegistries {
    configured(None, &[MIRROR], Some(OFFICIAL_NPM_REGISTRY))
}

fn plan(requested: Option<Registry>, c: &PluginRegistries) -> Vec<Registry> {
    registry_plan(requested.as_ref(), c).unwrap()
}

#[test]
fn normalize_registry_comparison_form() {
    assert_eq!(normalize_registry("https://REGISTRY.npmmirror.com").unwrap(), MIRROR);
    assert_eq!(normalize_registry("http://npm.corp.example:4873/prefix").unwrap(), "http://npm.corp.example:4873/prefix/");
    assert_eq!(normalize_registry(MIRROR).unwrap(), MIRROR);
}

#[test]
fn normalize_registry_refuses_non_http() {
    for url in ["registry.npmmirror.com", "ftp://x/", "file:///tmp", "", "https://"] {
        let error = normalize_registry(url).unwrap_err();
        assert!(error.contains("http(s) URL"), "{url}");
        assert!(!REGISTRY_URL.is_match(url), "{url}");
    }
    assert!(REGISTRY_URL.is_match(MIRROR));
}

#[test]
fn pnpm_own_public_first_then_fallbacks() {
    assert_eq!(plan(None, &shipped()), vec![None, reg(MIRROR)]);
    assert_eq!(plan(Some(None), &shipped()), vec![None, reg(MIRROR)]);
}

#[test]
fn requested_moves_to_front_when_configured() {
    assert_eq!(plan(Some(reg(MIRROR)), &shipped()), vec![reg(MIRROR), None]);
    assert_eq!(plan(Some(reg("https://REGISTRY.npmmirror.com")), &shipped()), vec![reg(MIRROR), None]);
    assert_eq!(plan(Some(None), &configured(reg(MIRROR), &[], Some(OFFICIAL_NPM_REGISTRY))), vec![None]);
}

#[test]
fn outside_registry_alone() {
    assert_eq!(plan(Some(reg(CORP)), &shipped()), vec![reg(CORP)]);
    assert_eq!(plan(None, &configured(reg(CORP), &[], Some(OFFICIAL_NPM_REGISTRY))), vec![reg(CORP)]);
    assert_eq!(plan(None, &configured(reg(CORP), &[MIRROR], Some(OFFICIAL_NPM_REGISTRY))), vec![reg(CORP), reg(MIRROR)]);
}

#[test]
fn private_own_registry_alone() {
    let corporate = configured(None, &[MIRROR], Some(CORP));
    assert_eq!(plan(None, &corporate), vec![None]);
    assert_eq!(plan(Some(None), &corporate), vec![None]);
    assert_eq!(plan(Some(reg(CORP)), &corporate), vec![reg(CORP)]);
    assert_eq!(plan(Some(reg(MIRROR)), &corporate), vec![reg(MIRROR)]);
}

#[test]
fn unknown_own_registry_alone() {
    let unknown = configured(None, &[MIRROR], None);
    assert_eq!(plan(None, &unknown), vec![None]);
    assert_eq!(plan(Some(reg(MIRROR)), &unknown), vec![reg(MIRROR)]);
}

#[test]
fn own_registry_naming_a_fallback_asked_once() {
    let mirrored = configured(None, &[MIRROR], Some(MIRROR));
    assert_eq!(plan(None, &mirrored), vec![None]);
    assert_eq!(plan(Some(reg(MIRROR)), &mirrored), vec![reg(MIRROR)]);
    assert_eq!(plan(None, &configured(None, &[MIRROR, CORP], Some(MIRROR))), vec![None, reg(CORP)]);
}

#[test]
fn each_registry_once() {
    assert_eq!(
        plan(None, &configured(reg(MIRROR), &[MIRROR, CORP], Some(OFFICIAL_NPM_REGISTRY))),
        vec![reg(MIRROR), reg(CORP)]
    );
}

const REGISTRY_LOG: &str = "ERR_PNPM_META_FETCH_FAIL  GET https://registry.npmjs.org/dsh-x: getaddrinfo ENOTFOUND registry.npmjs.org";

#[test]
fn attribute_failure_cases() {
    let name = parse_install_spec("dsh-x").unwrap();
    let git = parse_install_spec("github:acme/dsh-x").unwrap();
    let tarball = parse_install_spec("https://cdn.example.com/dsh-x-1.0.0.tgz").unwrap();
    for kind in ["network", "timeout", "not-found", "no-matching-version"] {
        assert_eq!(attribute_failure(kind, REGISTRY_LOG, &name), Attribution::Registry, "{kind}");
    }
    for kind in ["build-blocked", "disk-full", "permission", "integrity", "pnpm-missing", "unknown"] {
        assert_eq!(attribute_failure(kind, REGISTRY_LOG, &name), Attribution::Other, "{kind}");
    }
    assert_eq!(
        attribute_failure("network", "fatal: unable to access 'https://github.com/acme/dsh-x/': Could not resolve host: github.com", &git),
        Attribution::SpecHost
    );
    assert_eq!(
        attribute_failure("network", "ssh: Could not resolve hostname GITHUB.COM: nodename nor servname provided", &git),
        Attribution::SpecHost
    );
    assert_eq!(
        attribute_failure("network", "ERR_PNPM_FETCH_502  GET https://cdn.example.com/dsh-x-1.0.0.tgz: Bad Gateway", &tarball),
        Attribution::SpecHost
    );
    assert_eq!(attribute_failure("network", REGISTRY_LOG, &git), Attribution::Registry);
    assert_eq!(attribute_failure("network", REGISTRY_LOG, &tarball), Attribution::Registry);
    assert_eq!(
        attribute_failure("not-found", "ERR_PNPM_FETCH_404  GET https://registry.npmjs.org/left-pad: Not Found - 404", &git),
        Attribution::Registry
    );
    let log = "WARN  deprecated left-pad@1.0.0: see https://github.com/acme/dsh-x#readme\nERR_PNPM_META_FETCH_FAIL  GET https://registry.npmjs.org/left-pad: ETIMEDOUT";
    assert_eq!(attribute_failure("network", log, &git), Attribution::Registry);
    assert_eq!(attribute_failure("network", "ECONNRESET", &git), Attribution::Registry);
    assert_eq!(attribute_failure("network", "socket hang up", &name), Attribution::Registry);
}
