//! Evaluate the declarative part of a profile's disabled flags in the requesting
//! entry's context. The option nodes remain available to the profile editor.
use super::profile_tree::truthy;
use serde_json::Value;

mod source {
    use super::{truthy, Frame};
    include!("profile_condition_contract.rs");
}

pub(crate) struct Frame<'a> {
    parent: Option<&'a Frame<'a>>,
    row: Option<&'a Value>,
    platform: &'a str,
    profile_visible: bool,
    process_visible: bool,
}

impl Frame<'static> {
    pub(crate) fn desktop() -> Self {
        Self::new(match std::env::consts::OS {
            "windows" => "win32",
            "macos" => "darwin",
            other => other,
        })
    }
}

impl<'a> Frame<'a> {
    pub(crate) fn new(platform: &'a str) -> Self {
        Self {
            parent: None,
            row: None,
            platform,
            profile_visible: true,
            process_visible: true,
        }
    }

    pub(crate) fn child<'b>(&'b self, row: &'b Value) -> Frame<'b> {
        let unmodified = |name: &str| {
            ["isolate", "intercept"]
                .iter()
                .all(|field| match row.get(*field) {
                    None | Some(Value::Null) => true,
                    Some(Value::Object(map)) => {
                        !map.contains_key("__jsExpr") && !map.contains_key(name)
                    }
                    Some(_) => false,
                })
        };
        Frame {
            parent: Some(self),
            row: Some(row),
            platform: self.platform,
            profile_visible: self.profile_visible
                && unmodified(source::PROFILE_SERVICE)
                && unmodified("ctx"),
            process_visible: self.process_visible && unmodified("process"),
        }
    }

    pub(crate) fn disabled(&self) -> Option<bool> {
        source::disabled(self)
    }

    fn flag(&self, value: Option<&Value>) -> Option<bool> {
        let Some(expr) = value
            .and_then(|v| v.get("__jsExpr"))
            .and_then(Value::as_str)
        else {
            return Some(truthy(value));
        };
        let mut reader = Reader { text: expr };
        let result = reader.or(self, 0).ok()?;
        if !reader.rest().is_empty() {
            return None;
        }
        result.truth()
    }
}

// Preserve JavaScript operand types until the Loader applies Boolean to the result.
// Unknown scoped reads remain distinct from syntax outside the supported grammar.
#[derive(Clone, Copy, PartialEq)]
enum Operand<'a> {
    Bool(bool),
    String(&'a str),
    Profile,
    Unknown,
}
impl Operand<'_> {
    fn truth(self) -> Option<bool> {
        match self {
            Self::Bool(value) => Some(value),
            Self::String(value) => Some(!value.is_empty()),
            Self::Profile => Some(true),
            Self::Unknown => None,
        }
    }
}
type Expression<'a> = Result<Operand<'a>, ()>;
struct Reader<'a> {
    text: &'a str,
}

impl<'a> Reader<'a> {
    fn rest(&self) -> &'a str {
        self.text
            .trim_start_matches(|ch| matches!(ch, ' ' | '\n' | '\r' | '\t' | '\x0b' | '\x0c'))
    }

    fn take(&mut self, token: &str) -> bool {
        let Some(next) = self.rest().strip_prefix(token) else {
            return false;
        };
        self.text = next;
        true
    }

    fn expect(&mut self, token: &str) -> Result<(), ()> {
        self.take(token).then_some(()).ok_or(())
    }

    fn literal(&mut self) -> Result<&'a str, ()> {
        let text = self.rest();
        let quote = text
            .as_bytes()
            .first()
            .copied()
            .filter(|q| matches!(q, b'\'' | b'"'))
            .ok_or(())?;
        let end = text[1..].find(quote as char).ok_or(())? + 1;
        let value = &text[1..end];
        if value.contains(['\\', '\n', '\r', '\u{2028}', '\u{2029}']) {
            return Err(());
        }
        self.text = &text[end + 1..];
        Ok(value)
    }

    fn primary(&mut self, frame: &Frame<'a>, depth: u16) -> Expression<'a> {
        if depth > 64 {
            return Err(());
        }
        if self.take("!") {
            return Ok(self
                .primary(frame, depth + 1)?
                .truth()
                .map_or(Operand::Unknown, |value| Operand::Bool(!value)));
        }
        if self.take("(") {
            let result = self.or(frame, depth + 1)?;
            self.expect(")")?;
            return Ok(result);
        }
        if self.take("true") {
            return Ok(Operand::Bool(true));
        }
        if self.take("false") {
            return Ok(Operand::Bool(false));
        }
        if matches!(self.rest().as_bytes().first(), Some(b'\'' | b'"')) {
            return self.literal().map(Operand::String);
        }
        if self.take("process") {
            self.expect(".")?;
            self.expect("platform")?;
            return Ok(if frame.process_visible {
                Operand::String(frame.platform)
            } else {
                Operand::Unknown
            });
        }
        self.expect("ctx")?;
        self.expect(".")?;
        self.expect("get")?;
        self.expect("(")?;
        if self.literal()? != source::PROFILE_SERVICE {
            return Err(());
        }
        self.expect(")")?;
        if self.take("?.") || self.take(".") {
            self.expect("name")?;
            return Ok(if frame.profile_visible {
                Operand::String(source::PROFILE_NAME)
            } else {
                Operand::Unknown
            });
        }
        Ok(if frame.profile_visible {
            Operand::Profile
        } else {
            Operand::Unknown
        })
    }

    fn equality(&mut self, frame: &Frame<'a>, depth: u16) -> Expression<'a> {
        let mut left = self.primary(frame, depth)?;
        loop {
            let equal = if self.take("===") {
                true
            } else if self.take("!==") {
                false
            } else {
                break;
            };
            let right = self.primary(frame, depth)?;
            left = if left == Operand::Unknown || right == Operand::Unknown {
                Operand::Unknown
            } else {
                Operand::Bool((left == right) == equal)
            };
        }
        Ok(left)
    }

    fn and(&mut self, frame: &Frame<'a>, depth: u16) -> Expression<'a> {
        let mut left = self.equality(frame, depth)?;
        while self.take("&&") {
            let right = self.equality(frame, depth)?;
            if left.truth() == Some(true) {
                left = right;
            }
        }
        Ok(left)
    }

    fn or(&mut self, frame: &Frame<'a>, depth: u16) -> Expression<'a> {
        let mut left = self.and(frame, depth)?;
        while self.take("||") {
            let right = self.and(frame, depth)?;
            if left.truth() == Some(false) {
                left = right;
            }
        }
        Ok(left)
    }
}

#[cfg(test)]
mod tests {
    use super::Frame;
    use serde_json::{json, Value};

    fn at(frame: &Frame<'_>, rows: &[Value]) -> Option<bool> {
        match rows.split_first() {
            Some((row, tail)) => at(&frame.child(row), tail),
            None => frame.disabled(),
        }
    }

    #[test]
    fn unsupported_reads_and_unproven_scopes_stay_unresolved() {
        let desktop = Frame::new("win32");
        let scoped = json!({"group":true,"isolate":{"profileContext":"custom"}});
        for src in [
            "process.env.DSH_PRIMARY_RUNTIME",
            "custom()",
            "ctx.get('anotherService')",
            "process.platform == 'win32'",
            "process['platform']",
            "true; false",
            "ctx.get('profileContext')?.name !== 'desktop' || !process.env.DSH_PRIMARY_RUNTIME",
        ] {
            assert_eq!(
                at(&desktop, &[json!({"disabled":{"__jsExpr":src}})]),
                None,
                "{src}"
            );
        }
        let profile = json!({"disabled":{"__jsExpr":"!ctx.get('profileContext')"}});
        assert_eq!(at(&desktop, &[scoped.clone(), profile.clone()]), None);
        assert_eq!(at(&desktop, &[profile]), Some(false));
        assert_eq!(
            at(
                &desktop,
                &[
                    scoped,
                    json!({"disabled":{"__jsExpr":"false && !ctx.get('profileContext')"}})
                ]
            ),
            Some(false)
        );
        let guard = json!({"group":true,"disabled":{"__jsExpr":"!ctx.get('profileContext')"}});
        assert_eq!(at(&desktop, &[guard.clone()]), Some(false));
        assert_eq!(
            at(
                &desktop,
                &[guard, json!({"isolate":{"profileContext":true}})]
            ),
            None
        );
        let win = json!({"disabled":{"__jsExpr":"process.platform === 'win32'"}});
        assert_eq!(
            at(
                &desktop,
                &[json!({"group":true,"intercept":{"process":{}}}), win]
            ),
            None
        );
    }

    #[test]
    fn profile_and_home_conditions_reach_the_native_bootstrap_in_order() {
        use crate::desktop_profile::{DesktopProfile, PreparedDesktopProfile};
        let home = tempfile::tempdir().unwrap();
        let prepared = PreparedDesktopProfile::prepare(home.path()).unwrap();
        let personal = home.path().join("profiles/desktop/cordis.patch.yml");
        let shared = home.path().join("cordis.patch.yml");
        let general = "@deepseek-ai/dsh-client-ui-settings-general";
        let setting =
            "- id: ui-settings-general\n  disabled: !!js \"process.platform === 'win32'\"\n";
        std::fs::write(&personal, setting).unwrap();
        let profile = prepared.start().unwrap();
        assert!(profile
            .tree()
            .unwrap()
            .has_service("@deepseek-ai/dsh-settings")
            .unwrap());
        assert_eq!(
            profile.tree().unwrap().has_service(general).unwrap(),
            !cfg!(windows)
        );
        let contains_general = |p: &DesktopProfile| {
            p.module_bootstrap().unwrap()["entries"]
                .as_array()
                .unwrap()
                .iter()
                .any(|entry| entry["id"] == general)
        };
        assert_eq!(contains_general(&profile), !cfg!(windows));
        let override_text =
            "- id: ui-settings-general\n  disabled: !!js \"!ctx.get('profileContext')\"\n";
        std::fs::write(&shared, override_text).unwrap();
        let reopened = DesktopProfile::open_for_host(home.path()).unwrap();
        assert!(reopened.tree().unwrap().has_service(general).unwrap());
        assert!(contains_general(&reopened));
        assert_eq!(std::fs::read_to_string(&personal).unwrap(), setting);
        assert_eq!(std::fs::read_to_string(&shared).unwrap(), override_text);
    }

    #[test]
    #[ignore = "The Windows differential driver supplies the pinned Loader observations"]
    fn matches_fixed_loader() {
        let path = std::env::var_os("DSH_PROFILE_CONDITION_FIXTURE").unwrap();
        let input = std::fs::read(path).unwrap();
        let cases: Vec<Value> = serde_json::from_slice(&input).unwrap();
        assert!(!cases.is_empty());
        for case in cases {
            let ctx = Frame::new(case["platform"].as_str().unwrap());
            assert_eq!(
                at(&ctx, case["rows"].as_array().unwrap()),
                Some(case["disabled"].as_bool().unwrap()),
                "{case}"
            );
        }
    }
}
