//! The `@deepseek-ai/dsh-app-boot` reads the manager makes, on the port's
//! profile modules: `readProfileManifest`, `resolveBundleDir`,
//! `bundleManifest`, `bundlePatchPaths` + `loadOverlayPatches`,
//! `composeEntries`, `readProfilePatches`, `readBundlePatches`,
//! `evaluatePluginCompatibility`, `assertBundlePlatform`, and the
//! installation manifest (`profileContext.installAnchor`). Installation
//! packages are the embedded catalog's (`package_resources`); profile
//! packages are the profile's `node_modules`.
use super::failure::{incompatible_plugin, platform_failure, Failure};
use crate::host_environment::{assert_bundle_platform, HostEnvironmentFacts};
use crate::profile_packages::{resolve, Installed};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

pub type Row = Map<String, Value>;

/// The parts of `profileContext` the manager reads (`ProfileContext`).
#[derive(Clone, Debug)]
pub struct ProfileFacts {
    pub name: String,
    pub dir: PathBuf,
    /// `cordis.patch.yml` of the profile.
    pub patch_path: PathBuf,
    /// The bundles the running process started with.
    pub started_bundles: Vec<String>,
    pub cwd: String,
    pub home: PathBuf,
}

impl ProfileFacts {
    /// The facts of a profile directory.
    pub fn at(name: &str, dir: PathBuf, home: PathBuf, cwd: String) -> Self {
        let started_bundles = read_manifest(&dir).map(|manifest| bundle_selection(&manifest)).unwrap_or_default();
        Self { name: name.into(), patch_path: dir.join("cordis.patch.yml"), dir, started_bundles, cwd, home }
    }
}

/// `readProfileManifest('dsh', dir)`.
pub fn read_manifest(dir: &Path) -> Result<Value, String> {
    let path = dir.join("package.json");
    let bytes = std::fs::read(&path).map_err(|e| format!("dsh: failed to read profile manifest {}: {e}", path.display()))?;
    let value: Value = serde_json::from_slice(&bytes).map_err(|e| format!("dsh: failed to read profile manifest {}: {e}", path.display()))?;
    if !value.is_object() {
        return Err(format!("dsh: profile manifest {} must hold a JSON object", path.display()));
    }
    Ok(value)
}

/// `manifest.dsh?.profile?.bundles ?? []`.
pub fn bundle_selection(manifest: &Value) -> Vec<String> {
    manifest
        .pointer("/dsh/profile/bundles")
        .and_then(Value::as_array)
        .map(|names| names.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        .unwrap_or_default()
}

/// `manifest.dependencies ?? {}`.
pub fn dependencies(manifest: &Value) -> Map<String, Value> {
    manifest.get("dependencies").and_then(Value::as_object).cloned().unwrap_or_default()
}

/// The installation's own manifest (`JSON.parse(readFileSync(installAnchor))`).
pub fn installation_manifest() -> Result<Value, String> {
    let package = crate::package_resources::CATALOG.packages.get("@deepseek-ai/dsh").ok_or("Missing the dsh installation manifest")?;
    crate::package_resources::object(&package.manifest).map(Value::Object)
}

/// Where a bundle's files are (`resolveBundleDir`).
pub enum BundleDir {
    /// An installation package, by its catalog record.
    Embedded(&'static crate::package_resources::Package),
    Local(PathBuf),
}

impl BundleDir {
    /// The directory path as the original reports it; an installation
    /// package lives under the packaged root.
    pub fn path(&self) -> PathBuf {
        match self {
            Self::Embedded(package) => {
                let dir = Path::new(&package.manifest).parent().unwrap_or(Path::new(""));
                Path::new(crate::plugins::PACKAGED_ROOT).join(dir)
            }
            Self::Local(dir) => dir.clone(),
        }
    }
    pub fn manifest(&self) -> Result<Value, String> {
        match self {
            Self::Embedded(package) => crate::package_resources::object(&package.manifest).map(Value::Object),
            Self::Local(dir) => read_manifest(dir),
        }
    }
}

/// `resolveBundleDir('dsh', name, installAnchor, dir)`.
pub fn resolve_bundle_dir(name: &str, profile_dir: &Path) -> Result<BundleDir, String> {
    match resolve(name, profile_dir) {
        Some(Installed::Embedded(package)) => Ok(BundleDir::Embedded(package)),
        Some(Installed::Local(dir)) => Ok(BundleDir::Local(dir)),
        None => Err(format!(
            "dsh: cannot resolve profile bundle {} from the dsh installation or {}",
            Value::from(name),
            profile_dir.display()
        )),
    }
}

/// `bundleManifest(name, dir, anchor)`: the manifest when it declares a patch.
pub fn bundle_manifest(name: &str, profile_dir: &Path) -> Result<Option<Value>, String> {
    let manifest = resolve_bundle_dir(name, profile_dir)?.manifest()?;
    Ok(manifest.pointer("/dsh/bundle/patch").is_some().then_some(manifest))
}

/// `bundlePatchPaths(dir, bundle).flatMap(loadOverlayPatches)`.
pub fn bundle_patches(name: &str, profile_dir: &Path) -> Result<Vec<Row>, String> {
    let dir = resolve_bundle_dir(name, profile_dir)?;
    let manifest = dir.manifest()?;
    let Some(bundle) = manifest.pointer("/dsh/bundle") else { return Ok(Vec::new()) };
    let mut patches = Vec::new();
    match &dir {
        BundleDir::Embedded(package) => {
            for path in &package.patches {
                let bytes = crate::package_resources::bytes(path)?;
                patches.extend(crate::profile_yaml::patches(&String::from_utf8_lossy(bytes)).map_err(|e| format!("{path}: {e}"))?);
            }
        }
        BundleDir::Local(root) => {
            let paths: Vec<&str> = match &bundle["patch"] {
                Value::String(path) => vec![path.as_str()],
                Value::Array(items) => items
                    .iter()
                    .map(Value::as_str)
                    .collect::<Option<_>>()
                    .ok_or("dsh.bundle.patch must be a file path or a list of file paths")?,
                _ => return Err("dsh.bundle.patch must be a file path or a list of file paths".into()),
            };
            for path in paths {
                let file = PathBuf::from(super::install_spec::node_resolve(&root.to_string_lossy(), path));
                patches.extend(
                    crate::profile_preflight::patch_inputs::load_overlay_patches("dsh", &file).map_err(|e| e.to_string())?,
                );
            }
        }
    }
    Ok(patches)
}

/// `composeEntries([patches])`.
pub fn compose_entries(patches: &[Row]) -> Result<Vec<Value>, String> {
    Ok(crate::profile_tree::Tree::compose(patches.iter())?.rows().to_vec())
}

/// `flatten(rows)` of patch.ts: entries depth first, into group configs.
pub fn flatten(rows: &[Value]) -> Vec<Value> {
    let mut out = Vec::new();
    for row in rows {
        out.push(row.clone());
        if crate::profile_tree::truthy(row.get("group")) {
            if let Some(children) = row.get("config").and_then(Value::as_array) {
                out.extend(flatten(children));
            }
        }
    }
    out
}

/// The rows a bundle's patch composes (`bundleRows`): empty without a patch.
pub fn bundle_rows(name: &str, profile_dir: &Path) -> Result<Vec<Value>, String> {
    if bundle_manifest(name, profile_dir)?.is_none() {
        return Ok(Vec::new());
    }
    Ok(flatten(&compose_entries(&bundle_patches(name, profile_dir)?)?))
}

/// `readProfileVersionExemptions(dir)`.
pub fn exemptions(dir: &Path) -> crate::profile_compatibility::Exemptions {
    crate::profile_compatibility::read_profile(dir).exemptions
}

/// `getDshRuntimeVersion()`.
pub fn runtime_version() -> Result<String, String> {
    crate::profile_compatibility::runtime_version()
}

/// `evaluatePluginCompatibility(manifest, exemptions)` → the unexempted
/// issue as an `IncompatiblePlugin`, if any.
pub fn incompatibility(manifest: &Value, dir: &Path) -> Result<Option<Value>, Failure> {
    let runtime = Value::String(runtime_version()?);
    let issue = crate::profile_compatibility::evaluate(manifest, &exemptions(dir), &runtime)?;
    Ok(issue.filter(|issue| !issue.exempted).map(|issue| incompatible_plugin(&issue)))
}

/// `assertBundlePlatform(platforms, process.platform)`.
pub fn assert_platform(platforms: Option<&Value>) -> Result<(), Failure> {
    assert_bundle_platform(platforms, &HostEnvironmentFacts::default()).map_err(platform_failure)
}

/// The bundle layers the profile selects now (`readBundlePatches`).
pub fn read_bundle_patches(profile: &ProfileFacts) -> Result<Vec<Row>, String> {
    let names = bundle_selection(&read_manifest(&profile.dir)?);
    let permissions = crate::profile_compatibility::bundle_exemptions(&profile.dir, &names);
    let runtime = Value::String(runtime_version()?);
    let (layers, _) = crate::desktop_profile::load_layers(names, &profile.dir, &permissions, &runtime);
    Ok(layers.into_iter().flat_map(|layer| layer.patches).collect())
}

/// `loadOptionalPatches('dsh', patchPath) ?? []`.
pub fn read_patch_file(path: &Path) -> Result<Vec<Row>, String> {
    Ok(crate::profile_preflight::patch_inputs::load_optional_patches("dsh", path).map_err(|e| e.to_string())?.unwrap_or_default())
}

/// `readProfilePatches('dsh', profile)`: the bundle layers, then the profile patch.
pub fn read_profile_patches(profile: &ProfileFacts) -> Result<Vec<Row>, String> {
    let mut patches = read_bundle_patches(profile)?;
    patches.extend(read_patch_file(&profile.patch_path)?);
    Ok(patches)
}

/// `pathToFileURL(join(dir, 'package.json')).href` of a local bundle.
pub fn package_url(dir: &Path) -> String {
    crate::profile_preflight::patch_inputs::node_file_url(&dir.join("package.json")).unwrap_or_default()
}
