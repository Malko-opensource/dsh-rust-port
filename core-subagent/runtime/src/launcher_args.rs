use crate::dump_contracts::{PLUGIN_HELP, ROOT_HELP, ROOT_OPTIONS};
use serde_json::Value;

#[derive(Debug, PartialEq)]
pub(crate) enum Invocation<'a> {
    Help(&'static str),
    Version,
    Plugin {
        profile: &'a str,
        args: &'a [String],
    },
    Profile {
        profile: &'a str,
        template: Option<&'a str>,
        patches: Vec<String>,
        args: &'a [String],
    },
    Dump {
        profile: &'a str,
        template: Option<&'a str>,
        patches: Vec<String>,
        default_only: bool,
    },
    Schema {
        profile: &'a str,
        template: Option<&'a str>,
        patches: Vec<String>,
    },
}

fn negative_operand(value: &str) -> bool {
    static NUMBER: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"^-([0-9]+|[0-9]*\.[0-9]+)(e[+-]?[0-9]+)?$")
            .expect("Commander negative operand")
    });
    NUMBER.is_match(value)
}

pub(crate) fn parse(args: &[String], desktop_carrier: bool) -> Result<Invocation<'_>, String> {
    let first = args.first().map(String::as_str);
    let plugin = first == Some("plugin");
    let shorthand = !plugin && first.is_some_and(|s| !s.starts_with('-'));
    let mut profile = if shorthand { first } else { None };
    let mut rest = if plugin || shorthand {
        &args[1..]
    } else {
        args
    };
    let mut template = None;
    let mut patches = Vec::new();
    let mut full = false;
    let mut default_only = false;
    let mut schema = false;
    while let Some((arg, tail)) = rest.split_first() {
        if arg == "--" {
            rest = tail;
            break;
        }
        if !plugin && (arg == "--version" || arg.starts_with("-V")) {
            return Ok(Invocation::Version);
        }
        let (flag, inline) = arg
            .split_once('=')
            .map_or((arg.as_str(), None), |(f, v)| (f, Some(v)));
        let opt = ROOT_OPTIONS.iter().find(|(key, _, takes)| {
            *key == flag && (!plugin || flag == "--profile") && (inline.is_none() || *takes)
        });
        let Some(&(_, spec, takes)) = opt else {
            if plugin
                && arg.starts_with('-')
                && arg != "-"
                && !negative_operand(arg)
                && rest.iter().any(|s| matches!(s.as_str(), "-h" | "--help"))
            {
                return Ok(Invocation::Help(PLUGIN_HELP));
            }
            break;
        };
        rest = tail;
        let value = if takes {
            if let Some(value) = inline {
                value
            } else {
                let Some((value, tail)) = rest.split_first() else {
                    return Err(format!("error: option '{spec}' argument missing"));
                };
                rest = tail;
                value
            }
        } else {
            ""
        };
        match flag {
            "--profile" => {
                if profile.replace(value).is_some() {
                    return Err(format!("error: option '{spec}' argument '{value}' is invalid. select a profile only once"));
                }
            }
            "--from-default-profile" => template = Some(value),
            "--patch" => patches.push(value.to_owned()),
            "--dump-config" => full = true,
            "--dump-default-config" => default_only = true,
            "--dump-config-schema" => schema = true,
            _ => return Err(format!("unhandled launcher option {flag}")),
        }
    }
    let Some(profile) = profile else {
        if plugin {
            return Err("error: required option '--profile <name>' not specified".into());
        }
        if rest.iter().any(|s| matches!(s.as_str(), "-h" | "--help")) {
            return Ok(Invocation::Help(ROOT_HELP));
        }
        return Err("error: --profile <name> is required".into());
    };
    if profile.is_empty() {
        return Err("error: --profile needs a name".into());
    }
    let desktop = profile.eq_ignore_ascii_case("desktop");
    if desktop && !(plugin && desktop_carrier) {
        return Err(
            "error: profile \"desktop\" is managed exclusively by the Electron application".into(),
        );
    }
    if plugin {
        if rest.is_empty() {
            return Err(
                "error: plugin needs pnpm arguments to forward (e.g. add <package>)".into(),
            );
        }
        return Ok(Invocation::Plugin {
            profile: if desktop { "desktop" } else { profile },
            args: rest,
        });
    }
    if patches.iter().any(String::is_empty) {
        return Err("error: --patch needs a path".into());
    }
    if template == Some("") {
        return Err("error: --from-default-profile needs a name".into());
    }
    let dumps = full as u8 + default_only as u8 + schema as u8;
    if dumps == 0 {
        return Ok(Invocation::Profile {
            profile,
            template,
            patches,
            args: rest,
        });
    }
    if dumps > 1 {
        return Err("error: --dump-config, --dump-default-config, and --dump-config-schema are mutually exclusive".into());
    }
    if !rest.is_empty() {
        let quoted = rest
            .iter()
            .map(|s| Value::from(s.as_str()).to_string())
            .collect::<Vec<_>>()
            .join(" ");
        return Err(format!(
            "error: config dumps take no app arguments, got {quoted}"
        ));
    }
    if schema {
        return Ok(Invocation::Schema {
            profile,
            template,
            patches,
        });
    }
    if default_only && !patches.is_empty() {
        return Err(
            "error: --dump-default-config prints the bundle layers and takes no --patch".into(),
        );
    }
    Ok(Invocation::Dump {
        profile,
        template,
        patches,
        default_only,
    })
}
