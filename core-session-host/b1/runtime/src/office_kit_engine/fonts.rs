use super::{contract, error, preflight::Document, Budget, EngineOptions, Result};
use crate::file_version::FileVersion;
use indexmap::{IndexMap, IndexSet};
use regex::Regex;
use std::{
    collections::HashSet,
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{LazyLock, Mutex},
};
use unicode_normalization::UnicodeNormalization;

pub(super) fn normalize(s: &str) -> String {
    s.nfkc()
        .collect::<String>()
        .to_lowercase()
        .chars()
        .filter(|&c| !super::js_space(c) && c != '_' && c != '-')
        .collect()
}

pub(super) struct Prepared {
    pub files: Vec<PathBuf>,
    pub missing: Vec<crate::wire::WireText>,
    pub substitutions: IndexMap<String, String>,
    identities: IndexMap<PathBuf, FileVersion>,
}
impl Prepared {
    pub fn validate(&self, budget: &Budget<'_>) -> Result<()> {
        for (path, version) in &self.identities {
            budget.check()?;
            if !fs::symlink_metadata(path).is_ok_and(|m| m.is_file())
                || FileVersion::at(path).ok().flatten() != Some(*version)
            {
                return Err(error("failed"));
            }
        }
        Ok(())
    }
}
#[derive(Clone)]
struct Face {
    path: PathBuf,
    index: u32,
    name: String,
    aliases: HashSet<String>,
    style: u16,
}
fn optional(e: &std::io::Error) -> bool {
    matches!(
        e.kind(),
        std::io::ErrorKind::NotFound
            | std::io::ErrorKind::NotADirectory
            | std::io::ErrorKind::PermissionDenied
    )
}
fn collect(roots: &[PathBuf], limit: u64, budget: &Budget<'_>) -> Result<Vec<PathBuf>> {
    let mut pending: Vec<_> = roots.iter().rev().cloned().collect();
    let mut visited = HashSet::new();
    let mut files = Vec::new();
    while let Some(path) = pending.pop() {
        budget.check()?;
        let path = match dunce::canonicalize(path) {
            Ok(p) => p,
            Err(e) if optional(&e) => continue,
            Err(_) => return Err(error("failed")),
        };
        if !visited.insert(path.clone()) {
            continue;
        }
        let meta = match fs::metadata(&path) {
            Ok(m) => m,
            Err(e) if optional(&e) => continue,
            Err(_) => return Err(error("failed")),
        };
        if meta.is_dir() {
            let entries = match fs::read_dir(&path) {
                Ok(e) => e,
                Err(e) if optional(&e) => continue,
                Err(_) => return Err(error("failed")),
            };
            let mut dirs = entries
                .map(|e| e.map(|v| v.path()))
                .collect::<std::io::Result<Vec<_>>>()
                .map_err(|_| error("failed"))?;
            dirs.sort();
            pending.extend(dirs.into_iter().rev());
        } else if meta.is_file()
            && path.extension().and_then(|v| v.to_str()).is_some_and(|e| {
                contract::FONT_EXTENSIONS
                    .iter()
                    .any(|s| s[1..].eq_ignore_ascii_case(e))
            })
        {
            if files.len() as u64 >= limit {
                return Err(error("failed"));
            }
            files.push(path);
        }
    }
    Ok(files)
}
fn windows_roots() -> Vec<PathBuf> {
    let mut roots = vec![std::env::var_os("SystemRoot")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"))
        .join("Fonts")];
    if let Some(local) = local_app_data() {
        roots.push(local.join(r"Microsoft\Windows\Fonts"));
    }
    roots
}
fn local_app_data() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join(r"AppData\Local"))
        })
}
static OFFICE_FILE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(contract::OFFICE_FILE_PATTERN).unwrap());
fn supplemental(budget: &Budget<'_>) -> Result<Vec<PathBuf>> {
    let mut paths = Vec::new();
    if let Some(dir) = ["ProgramFiles", "ProgramFiles(x86)"]
        .iter()
        .filter_map(std::env::var_os)
        .map(|v| PathBuf::from(v).join(r"Microsoft Office\root\vfs\Fonts\private"))
        .find(|p| p.is_dir())
    {
        for entry in fs::read_dir(dir).map_err(|_| error("failed"))? {
            let entry = entry.map_err(|_| error("failed"))?;
            if entry.file_type().is_ok_and(|s| s.is_file())
                && OFFICE_FILE.is_match(&entry.file_name().to_string_lossy())
            {
                paths.push(entry.path());
            }
        }
        paths.sort();
    }
    if let Some(dir) = local_app_data().map(|p| p.join(r"Microsoft\FontCache")) {
        let mut pending = vec![dir];
        let mut cloud = Vec::new();
        while let Some(dir) = pending.pop() {
            budget.check()?;
            let entries = match fs::read_dir(dir) {
                Ok(e) => e,
                Err(e) if optional(&e) => continue,
                Err(_) => return Err(error("failed")),
            };
            for item in entries {
                let entry = item.map_err(|_| error("failed"))?;
                let file_type = entry.file_type().map_err(|_| error("failed"))?;
                if file_type.is_dir() && entry.file_name() != "PreviewFont" {
                    pending.push(entry.path());
                } else if file_type.is_file()
                    && entry
                        .path()
                        .extension()
                        .and_then(|s| s.to_str())
                        .is_some_and(|e| {
                            contract::FONT_EXTENSIONS
                                .iter()
                                .any(|v| v[1..].eq_ignore_ascii_case(e))
                        })
                {
                    cloud.push(entry.path());
                }
            }
        }
        cloud.sort_by(|a, b| b.cmp(a));
        paths.extend(cloud);
    }
    let mut seen = HashSet::new();
    paths.retain(|p| seen.insert(p.file_name().unwrap().to_string_lossy().to_lowercase()));
    Ok(paths)
}
fn read_font(path: &Path, version: FileVersion, budget: &Budget<'_>) -> Result<Vec<u8>> {
    let mut f = fs::File::open(path).map_err(|_| error("failed"))?;
    if FileVersion::from_file(&f).ok().flatten() != Some(version) {
        return Err(error("failed"));
    }
    let mut data = Vec::new();
    let mut bytes = [0u8; 65536];
    let mut reader = (&mut f).take(version.size + 1);
    loop {
        budget.check()?;
        let n = reader.read(&mut bytes).map_err(|_| error("failed"))?;
        if n == 0 {
            break;
        }
        data.extend_from_slice(&bytes[..n]);
    }
    if data.len() as u64 != version.size
        || FileVersion::from_file(&f).ok().flatten() != Some(version)
    {
        return Err(error("failed"));
    }
    Ok(data)
}
// Re-enumerate and reopen every path per request. Only font-face metadata from
// the same open-file version is reusable across converter slots.
#[derive(Default)]
pub(super) struct Cache(Mutex<IndexMap<PathBuf, (FileVersion, Vec<Face>)>>);
fn catalog(
    paths: Vec<PathBuf>,
    options: &EngineOptions,
    ids: &mut IndexMap<PathBuf, FileVersion>,
    cache: &Cache,
    budget: &Budget<'_>,
) -> Result<Vec<Face>> {
    let mut faces = Vec::new();
    for path in paths {
        budget.check()?;
        let file = match fs::File::open(&path) {
            Ok(f) => f,
            Err(e) if optional(&e) => continue,
            Err(_) => return Err(error("failed")),
        };
        let Some(version) = FileVersion::from_file(&file).map_err(|_| error("failed"))? else {
            continue;
        };
        if version.size > options.max_font_file_bytes {
            continue;
        }
        ids.insert(path.clone(), version);
        if let Some((_, cached)) = cache
            .0
            .lock()
            .unwrap()
            .get(&path)
            .filter(|(v, _)| *v == version)
        {
            faces.extend(cached.iter().cloned());
            continue;
        }
        let bytes = read_font(&path, version, budget)?;
        let first = faces.len();
        for index in 0..ttf_parser::fonts_in_collection(&bytes).unwrap_or(1) {
            let Ok(face) = ttf_parser::Face::parse(&bytes, index) else {
                continue;
            };
            let mut family = None;
            let mut fallback = None;
            let mut aliases = HashSet::new();
            for name in face.names() {
                if ![1, 4, 6, 16].contains(&name.name_id) {
                    continue;
                }
                let Some(value) = name.to_string() else {
                    continue;
                };
                if value.is_empty() {
                    continue;
                }
                if name.name_id == 1 {
                    fallback.get_or_insert_with(|| value.clone());
                    if name.language_id == 0x409 {
                        family.get_or_insert_with(|| value.clone());
                    }
                }
                aliases.insert(normalize(&value));
            }
            if let Some(name) = family.or(fallback) {
                let style = u16::from(face.is_italic()) * 10000
                    + face.weight().to_number().abs_diff(400)
                    + face.width().to_number().abs_diff(5) * 100;
                faces.push(Face {
                    path: path.clone(),
                    index,
                    name,
                    aliases,
                    style,
                });
            }
        }
        let mut saved = cache.0.lock().unwrap();
        saved.shift_remove(&path);
        while saved.len() as u64 >= options.max_font_files {
            saved.shift_remove_index(0);
        }
        saved.insert(path, (version, faces[first..].to_vec()));
    }
    Ok(faces)
}
fn priority(requested: &str, groups: &[Vec<String>], symbols: bool) -> IndexSet<String> {
    let key = normalize(requested);
    let mut families = IndexSet::from([key.clone()]);
    let matching: Vec<_> = groups.iter().filter(|g| g.contains(&key)).collect();
    let generic = if matches!(key.as_str(), "serif" | "monospace") {
        key.as_str()
    } else {
        matching
            .iter()
            .flat_map(|g| g.iter())
            .find(|s| matches!(s.as_str(), "serif" | "sansserif" | "monospace"))
            .map(String::as_str)
            .unwrap_or("sansserif")
    };
    for group in matching.iter() {
        families.extend(group.iter().cloned());
    }
    for kind in [symbols.then_some("symbol"), Some(generic)]
        .into_iter()
        .flatten()
    {
        for group in groups.iter().filter(|g| g.iter().any(|v| v == kind)) {
            families.extend(group.iter().cloned());
        }
    }
    families
}
static SYMBOL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\p{S}").unwrap());
pub(super) fn prepare(
    cache: &Cache,
    document: &Document,
    options: &EngineOptions,
    dir: &Path,
    budget: &Budget<'_>,
) -> Result<Prepared> {
    let configured = options
        .font_directories
        .clone()
        .unwrap_or_else(windows_roots);
    let mut identities = IndexMap::new();
    let paths = collect(&configured, options.max_font_files, budget)?;
    let mut faces = catalog(paths, options, &mut identities, cache, budget)?;
    if options.font_directories.is_none() {
        let aliases: HashSet<_> = faces
            .iter()
            .flat_map(|f| f.aliases.iter().cloned())
            .collect();
        let mut extra = supplemental(budget)?;
        let primary_files: HashSet<_> = faces.iter().map(|face| &face.path).collect();
        let remaining = options
            .max_font_files
            .saturating_sub(primary_files.len() as u64);
        extra.truncate(usize::try_from(remaining).unwrap_or(usize::MAX));
        faces.extend(
            catalog(extra, options, &mut identities, cache, budget)?
                .into_iter()
                .filter(|f| {
                    f.aliases
                        .iter()
                        .any(|s| contract::OFFICE_FAMILIES.contains(&s.as_str()))
                        && !f.aliases.iter().any(|s| aliases.contains(s))
                }),
        );
    }
    let groups = options
        .font_fallbacks
        .as_ref()
        .map(|g| {
            g.iter()
                .map(|row| row.iter().map(|s| normalize(s)).collect())
                .collect::<Vec<_>>()
        })
        .unwrap_or_else(|| {
            contract::FALLBACKS
                .iter()
                .map(|row| row.iter().map(|s| normalize(s)).collect())
                .collect()
        });
    let symbols = !document.points.iter().any(|c| c.is_alphanumeric())
        && document
            .points
            .iter()
            .any(|c| SYMBOL.is_match(c.encode_utf8(&mut [0; 4])));
    let mut imported = IndexMap::new();
    let mut used = 0;
    let mut missing = Vec::new();
    let mut substitutions = IndexMap::new();
    fs::create_dir(dir).map_err(|_| error("failed"))?;
    for family in document
        .families
        .values()
        .map(String::as_str)
        .chain(std::iter::once("sans-serif"))
    {
        budget.check()?;
        let key = normalize(family);
        let absent = document.families.contains_key(&key)
            && !contract::GENERIC.contains(&key.as_str())
            && !faces.iter().any(|f| f.aliases.contains(&key));
        if absent {
            missing.push(family.into());
        }
        let order = priority(family, &groups, symbols);
        let mut ranked = faces
            .iter()
            .map(|f| {
                let r = f
                    .aliases
                    .iter()
                    .filter_map(|s| order.get_index_of(s))
                    .min()
                    .unwrap_or(order.len());
                (r, f)
            })
            .collect::<Vec<_>>();
        ranked.sort_by(|(a, x), (b, y)| {
            a.cmp(b)
                .then(x.style.cmp(&y.style))
                .then(x.path.cmp(&y.path))
                .then(x.index.cmp(&y.index))
        });
        let mut needed = document.points.clone();
        let mut selected = HashSet::new();
        for (_, f) in ranked {
            budget.check()?;
            let bytes = read_font(&f.path, identities[&f.path], budget)?;
            let face = ttf_parser::Face::parse(&bytes, f.index).map_err(|_| error("failed"))?;
            let old = needed.len();
            needed.retain(|c| face.glyph_index(*c).is_none());
            if old > 0 && old == needed.len() {
                continue;
            }
            if selected.insert(&f.path) {
                if absent && selected.len() == 1 {
                    substitutions.insert(family.to_owned(), f.name.clone());
                }
                if !imported.contains_key(&f.path) {
                    used += bytes.len() as u64;
                    if used > options.max_loaded_font_bytes {
                        return Err(error("failed"));
                    }
                    let destination = dir.join(format!(
                        "{}.{}",
                        imported.len(),
                        f.path.extension().unwrap_or_default().to_string_lossy()
                    ));
                    let mut file = fs::File::options()
                        .write(true)
                        .create_new(true)
                        .open(&destination)
                        .map_err(|_| error("failed"))?;
                    file.write_all(&bytes).map_err(|_| error("failed"))?;
                    imported.insert(f.path.clone(), destination);
                }
            }
            if needed.is_empty() {
                break;
            }
        }
    }
    Ok(Prepared {
        files: imported.into_values().collect(),
        missing,
        substitutions,
        identities,
    })
}
pub(super) fn profile_xml(substitutes: &IndexMap<String, String>) -> String {
    let mut aliases = IndexMap::new();
    for (family, replacement) in substitutes {
        let mut key = String::new();
        for c in family.chars() {
            let c = if ('\u{ff00}'..='\u{ff5e}').contains(&c) {
                char::from_u32(c as u32 - 65248).unwrap()
            } else {
                c
            };
            if !c.is_ascii() || c.is_ascii_alphanumeric() || ";()".contains(c) {
                key.push(c.to_ascii_lowercase());
            }
        }
        let key = contract::LOCAL_NAMES
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| v.to_string())
            .unwrap_or(key);
        aliases.insert(key, replacement);
    }
    for (key, v) in aliases.clone() {
        let mut from = key.as_str();
        while let Some((_, to)) = contract::METRIC_NAMES.iter().find(|(k, _)| *k == from) {
            aliases.entry(to.to_string()).or_insert(v);
            from = to;
        }
    }
    let esc = |s: &str| {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&apos;")
    };
    let mut nodes = String::new();
    for (k, v) in aliases {
        nodes += &format!(
            r#"<node oor:name="{}" oor:op="replace"><prop oor:name="SubstFonts" oor:op="fuse"><value>{}</value></prop></node>"#,
            esc(&k),
            esc(v)
        );
    }
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><oor:items xmlns:oor="http://openoffice.org/2001/registry"><item oor:path="/org.openoffice.Office.Calc/Input"><prop oor:name="WarnActiveSheet" oor:op="fuse"><value>false</value></prop></item><item oor:path="/org.openoffice.VCL/FontSubstitutions/en">{nodes}</item></oor:items>
"#
    )
}
