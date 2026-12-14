//! The bundled Windows sandbox ACL diagnosis skill
//! (packages/sandbox/sandbox-windows-acl/src/acl-skill.ts).
//!
//! The assets are embedded verbatim (`assets/diagnose-windows-sandbox-acl`).
//! As in the original, registration writes a private filesystem copy of the
//! resources (`dsh-acl-skill-*` under the temp directory, files created
//! exclusively with mode 0600) so external PowerShell can execute the
//! script by path; disposing the registration removes the copy.
use crate::plugin_host::registries::skills::{Skill, Skills};
use crate::plugin_host::Context;
use serde_json::json;
use std::path::{Path, PathBuf};

/// Bundled skill that diagnoses Windows sandbox ACL failures.
pub const ACL_DIAGNOSIS_SKILL: &str = "diagnose-windows-sandbox-acl";
/// Provider name the skill is registered under.
const PROVIDER: &str = "dsh-windows-acl";

/// The packaged resources, relative path → bytes.
pub const RESOURCES: [(&str, &str); 2] = [
    ("SKILL.md", include_str!("assets/diagnose-windows-sandbox-acl/SKILL.md")),
    (
        "scripts/diagnose-windows-sandbox-acl.ps1",
        include_str!("assets/diagnose-windows-sandbox-acl/scripts/diagnose-windows-sandbox-acl.ps1"),
    ),
];

/// `parseSkill`: the YAML frontmatter's non-empty `description` and the
/// trimmed body after it.
pub fn parse_skill(raw: &str, path: &str) -> Result<(String, String), String> {
    let no_frontmatter = || format!("dsh-sandbox-windows-acl: {path} has no YAML frontmatter");
    let after_open = raw
        .strip_prefix("---\r\n")
        .or_else(|| raw.strip_prefix("---\n"))
        .ok_or_else(no_frontmatter)?;
    let open_len = raw.len() - after_open.len();
    // The lazy `([\s\S]*?)\r?\n---(?:\r?\n|$)`: the first closing fence.
    let mut search = 0;
    let (metadata, consumed) = loop {
        let Some(found) = after_open[search..].find("\n---") else {
            return Err(no_frontmatter());
        };
        let newline = search + found;
        let fence_end = newline + 4;
        let rest = &after_open[fence_end..];
        let closer = if rest.is_empty() {
            Some(0)
        } else if rest.starts_with("\r\n") {
            Some(2)
        } else if rest.starts_with('\n') {
            Some(1)
        } else {
            None
        };
        if let Some(closer) = closer {
            let body_end = if after_open[..newline].ends_with('\r') { newline - 1 } else { newline };
            break (&after_open[..body_end], open_len + fence_end + closer);
        }
        search = newline + 1;
    };
    let description = yaml_rust2::YamlLoader::load_from_str(metadata)
        .ok()
        .and_then(|documents| documents.into_iter().next())
        .and_then(|document| document["description"].as_str().map(str::to_owned))
        .filter(|description| !description.is_empty())
        .ok_or_else(|| format!("dsh-sandbox-windows-acl: {path} has no description"))?;
    Ok((description, crate::plugins::permissions::js_trim(&raw[consumed..]).to_owned()))
}

fn write_private(path: &Path, contents: &str) -> std::io::Result<()> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    std::io::Write::write_all(&mut options.open(path)?, contents.as_bytes())
}

fn materialize() -> Result<PathBuf, String> {
    let directory = tempfile::Builder::new()
        .prefix("dsh-acl-skill-")
        .tempdir()
        .map_err(|error| error.to_string())?
        .keep();
    let populate = || -> std::io::Result<()> {
        std::fs::create_dir(directory.join("scripts"))?;
        for (relative, contents) in RESOURCES {
            write_private(&directory.join(relative), contents)?;
        }
        Ok(())
    };
    if let Err(error) = populate() {
        let _ = std::fs::remove_dir_all(&directory);
        return Err(error.to_string());
    }
    Ok(directory)
}

/// Register the bundled diagnosis skill with a private resource directory
/// owned by `ctx`'s fiber (`registerAclDiagnosisSkill`). Invalid packaged
/// assets fail registration; disposal removes the directory.
pub fn register_acl_diagnosis_skill(ctx: &Context) -> Result<(), String> {
    let skills = ctx
        .get::<Skills>("skills")
        .ok_or("the skills service is unavailable")?;
    let directory = materialize()?;
    let owned = directory.clone();
    ctx.effect(move || {
        let _ = std::fs::remove_dir_all(&owned);
    })?;
    let locator = directory.join("SKILL.md");
    let locator_text = locator.to_string_lossy().into_owned();
    let raw = std::fs::read_to_string(&locator).map_err(|error| error.to_string())?;
    let (description, content) = parse_skill(&raw, &locator_text)?;
    skills.register(
        ctx,
        Skill {
            name: ACL_DIAGNOSIS_SKILL.into(),
            description,
            provider: PROVIDER.into(),
            content,
            resource_base: Some(json!({"kind": "directory", "path": directory.to_string_lossy()})),
            model_invocable: true,
            user_invocable: true,
        },
    )?;
    Ok(())
}
