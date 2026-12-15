//! The desktop client version every shell reports (`client_metadata`): one
//! source, `desktop/client-build-version.txt`, overridden by the
//! `DSH_CLIENT_VERSION` build environment (as desktop/build.rs did). The
//! file stays in desktop/ while tools/port-tree.mjs and tools/adapter-map.json
//! name it there; it moves here when desktop/ retires (gpui-migration.md step 6).
fn main() {
    const FALLBACK_VERSION: &str = include_str!("../desktop/client-build-version.txt");
    println!("cargo:rerun-if-changed=../desktop/client-build-version.txt");
    println!("cargo:rerun-if-env-changed=DSH_CLIENT_VERSION");
    let client_version = match std::env::var("DSH_CLIENT_VERSION") {
        Ok(version) => version,
        Err(std::env::VarError::NotPresent) => FALLBACK_VERSION.trim_end_matches(['\r', '\n']).to_owned(),
        Err(error) => panic!("Cannot read DSH_CLIENT_VERSION: {error}"),
    };
    assert!(!client_version.contains(['\r', '\n', '\0']), "Invalid DSH_CLIENT_VERSION");
    println!("cargo:rustc-env=DSH_CLIENT_VERSION={client_version}");
}
