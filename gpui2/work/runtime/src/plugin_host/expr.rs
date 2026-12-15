//! Evaluates the `!!js` expressions of loader entries (vendor/loader
//! config/utils.ts: `with (ctx) { return eval(expr) }`).
//!
//! Identifiers resolve against the entry context first (`ctx`, `baseUrl`,
//! `dshHomePath`, and provided services by name), then the process globals
//! (`process`, `JSON`, `Number`, `String`, `Boolean`). Shipped bundles and
//! snapshot patches use a small expression subset: environment reads, the
//! process directory and platform, `??`/`||`/`&&`, `==`/`===` and their
//! negations, `!`, unary `-`, the conditional operator, `JSON.parse`,
//! `Array#includes`, and the `node:path` and `node:module` helpers that
//! locate packaged files. Anything else is an evaluation error, and an error
//! is never turned into a value: the caller fails the entry.
use super::context::Context;
use serde_json::{Map, Number, Value as Json};

/// A JavaScript value restricted to what the supported subset can produce.
#[derive(Clone, Debug, PartialEq)]
pub enum Js {
    Undefined,
    Json(Json),
    /// A builtin object or bound function reachable from the scope.
    Host(Host),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Host {
    Process,
    Env,
    Ctx,
    JsonNs,
    PathModule,
    ModuleModule,
    Require,
    Method(Box<Js>, String),
    DshHomePath,
    NumberFn,
    StringFn,
    BooleanFn,
}

impl Js {
    /// JavaScript truthiness of the value itself (host objects are truthy).
    pub fn truthy(&self) -> bool {
        match self {
            Js::Undefined => false,
            Js::Host(_) => true,
            Js::Json(value) => crate::profile_tree::truthy(Some(value)),
        }
    }
    fn nullish(&self) -> bool {
        matches!(self, Js::Undefined | Js::Json(Json::Null))
    }
    fn string(text: impl Into<String>) -> Self {
        Js::Json(Json::String(text.into()))
    }
    pub fn into_json(self) -> Json {
        match self {
            Js::Json(value) => value,
            _ => Json::Null,
        }
    }
}

struct Parser<'s, 'a> {
    text: &'s str,
    pos: usize,
    scope: &'s Context,
    base_url: Option<&'a str>,
    /// Depth of short-circuited operands: parsed, never evaluated.
    skip: usize,
}

type Result<T> = std::result::Result<T, String>;

impl<'s, 'a> Parser<'s, 'a> {
    fn rest(&self) -> &'s str {
        &self.text[self.pos..]
    }
    fn skip(&mut self) {
        let trimmed = self.rest().trim_start();
        self.pos = self.text.len() - trimmed.len();
    }
    fn eat(&mut self, token: &str) -> bool {
        self.skip();
        if self.rest().starts_with(token) {
            // Do not split `===` into `==` + `=` or `??` from `?.`.
            let after = &self.rest()[token.len()..];
            if (token == "?" && (after.starts_with('?') || after.starts_with('.')))
                || (token == "!" && after.starts_with('='))
                || (token == "=" && after.starts_with('='))
                || (token == "|" && after.starts_with('|'))
                || (token == "&" && after.starts_with('&'))
            {
                return false;
            }
            self.pos += token.len();
            true
        } else {
            false
        }
    }
    fn expect(&mut self, token: &str) -> Result<()> {
        if self.eat(token) {
            Ok(())
        } else {
            Err(format!("expected {token:?} at {:?}", self.rest()))
        }
    }

    /// Parse one operand; when `skipped`, without evaluating it.
    fn lazy(&mut self, skipped: bool, parse: fn(&mut Self) -> Result<Js>) -> Result<Js> {
        if skipped {
            self.skip += 1;
        }
        let value = parse(self);
        if skipped {
            self.skip -= 1;
            return value.map(|_| Js::Undefined);
        }
        value
    }
    fn conditional(&mut self) -> Result<Js> {
        let test = self.nullish()?;
        if self.eat("?") {
            let take = test.truthy();
            let yes = self.lazy(!take, Self::conditional)?;
            self.expect(":")?;
            let no = self.lazy(take, Self::conditional)?;
            return Ok(if take { yes } else { no });
        }
        Ok(test)
    }
    fn nullish(&mut self) -> Result<Js> {
        let mut left = self.or()?;
        while self.eat("??") {
            let right = self.lazy(!left.nullish(), Self::or)?;
            if left.nullish() {
                left = right;
            }
        }
        Ok(left)
    }
    fn or(&mut self) -> Result<Js> {
        let mut left = self.and()?;
        while self.eat("||") {
            let right = self.lazy(left.truthy(), Self::and)?;
            if !left.truthy() {
                left = right;
            }
        }
        Ok(left)
    }
    fn and(&mut self) -> Result<Js> {
        let mut left = self.equality()?;
        while self.eat("&&") {
            let right = self.lazy(!left.truthy(), Self::equality)?;
            if left.truthy() {
                left = right;
            }
        }
        Ok(left)
    }
    fn equality(&mut self) -> Result<Js> {
        let mut left = self.unary()?;
        loop {
            let (negate, strict) = if self.eat("===") {
                (false, true)
            } else if self.eat("==") {
                (false, false)
            } else if self.eat("!==") {
                (true, true)
            } else if self.eat("!=") {
                (true, false)
            } else {
                return Ok(left);
            };
            let right = self.unary()?;
            let equal = if strict {
                strict_equal(&left, &right)
            } else {
                loose_equal(&left, &right)
            };
            left = Js::Json(Json::Bool(equal != negate));
        }
    }
    fn unary(&mut self) -> Result<Js> {
        if self.eat("!") {
            let value = self.unary()?;
            return Ok(Js::Json(Json::Bool(!value.truthy())));
        }
        if self.eat("-") {
            let value = self.unary()?;
            if self.skip > 0 {
                return Ok(Js::Undefined);
            }
            return Ok(number(-to_number(&value)));
        }
        self.postfix()
    }
    fn postfix(&mut self) -> Result<Js> {
        let mut value = self.primary()?;
        loop {
            if self.eat("?.") {
                let name = self.identifier()?;
                if value.nullish() {
                    value = Js::Undefined;
                    continue;
                }
                value = self.member(value, &name)?;
            } else if self.eat(".") {
                let name = self.identifier()?;
                value = self.member(value, &name)?;
            } else if self.eat("(") {
                let mut args = Vec::new();
                if !self.eat(")") {
                    loop {
                        args.push(self.conditional()?);
                        if self.eat(")") {
                            break;
                        }
                        self.expect(",")?;
                    }
                }
                value = self.call(value, args)?;
            } else {
                return Ok(value);
            }
        }
    }
    fn identifier(&mut self) -> Result<String> {
        self.skip();
        let len = self
            .rest()
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '$'))
            .unwrap_or(self.rest().len());
        if len == 0 {
            return Err(format!("expected an identifier at {:?}", self.rest()));
        }
        let name = self.rest()[..len].to_owned();
        self.pos += len;
        Ok(name)
    }
    fn primary(&mut self) -> Result<Js> {
        self.skip();
        if self.eat("(") {
            let value = self.conditional()?;
            self.expect(")")?;
            return Ok(value);
        }
        if self.eat("[") {
            let mut items = Vec::new();
            if !self.eat("]") {
                loop {
                    items.push(self.conditional()?.into_json());
                    if self.eat("]") {
                        break;
                    }
                    self.expect(",")?;
                }
            }
            return Ok(Js::Json(Json::Array(items)));
        }
        let rest = self.rest();
        if let Some(quote) = rest.chars().next().filter(|c| *c == '\'' || *c == '"') {
            let mut out = String::new();
            let mut chars = rest[1..].char_indices();
            while let Some((i, c)) = chars.next() {
                if c == quote {
                    self.pos += 1 + i + 1;
                    return Ok(Js::string(out));
                }
                if c == '\\' {
                    match chars.next() {
                        Some((_, 'n')) => out.push('\n'),
                        Some((_, 't')) => out.push('\t'),
                        Some((_, other)) => out.push(other),
                        None => break,
                    }
                } else {
                    out.push(c);
                }
            }
            return Err("unterminated string literal".into());
        }
        if rest.starts_with(|c: char| c.is_ascii_digit()) {
            let len = rest
                .find(|c: char| !(c.is_ascii_digit() || c == '.'))
                .unwrap_or(rest.len());
            let number: f64 = rest[..len].parse().map_err(|_| "invalid number")?;
            self.pos += len;
            return Ok(Js::Json(
                Number::from_f64(number).map_or(Json::Null, Json::Number),
            ));
        }
        let name = self.identifier()?;
        Ok(match name.as_str() {
            "undefined" => Js::Undefined,
            "null" => Js::Json(Json::Null),
            "true" => Js::Json(Json::Bool(true)),
            "false" => Js::Json(Json::Bool(false)),
            "ctx" => Js::Host(Host::Ctx),
            "dshHomePath" => Js::Host(Host::DshHomePath),
            "baseUrl" => match self.base_url {
                Some(url) => Js::string(url),
                None => Js::Undefined,
            },
            other if self.scope.has(other) => self.service(other)?,
            "process" => Js::Host(Host::Process),
            "JSON" => Js::Host(Host::JsonNs),
            "Number" => Js::Host(Host::NumberFn),
            "String" => Js::Host(Host::StringFn),
            "Boolean" => Js::Host(Host::BooleanFn),
            // A short-circuited operand never resolves its names.
            _ if self.skip > 0 => Js::Undefined,
            other => return Err(format!("{other} is not defined")),
        })
    }
    /// The expression view of a provided service.
    fn service(&self, name: &str) -> Result<Js> {
        if self.skip > 0 {
            return Ok(Js::Undefined);
        }
        match self.scope.bridge(name).and_then(|bridge| bridge.project()) {
            Some(value) => Ok(Js::Json(value)),
            None => Err(format!("service {name} has no expression view")),
        }
    }
    fn member(&mut self, value: Js, name: &str) -> Result<Js> {
        if self.skip > 0 {
            return Ok(Js::Undefined);
        }
        let scope = self.scope;
        Ok(match (&value, name) {
            (Js::Host(Host::Process), "env") => Js::Host(Host::Env),
            (Js::Host(Host::Process), "platform") => Js::string(scope.facts().platform),
            (Js::Host(Host::Env), key) => scope
                .facts()
                .env
                .get(key)
                .map_or(Js::Undefined, |text| Js::string(text.clone())),
            (Js::Host(Host::Ctx), "baseUrl") => match self.base_url {
                Some(url) => Js::string(url),
                None => Js::Undefined,
            },
            (Js::Host(Host::Ctx), "get") => {
                Js::Host(Host::Method(Box::new(value), name.to_owned()))
            }
            (Js::Host(Host::Ctx), service) => {
                if scope.has(service) {
                    self.service(service)?
                } else {
                    Js::Undefined
                }
            }
            (Js::Json(Json::Object(map)), key) => {
                map.get(key).cloned().map_or(Js::Undefined, Js::Json)
            }
            (Js::Json(Json::String(text)), "length") => {
                Js::Json(Json::from(text.encode_utf16().count()))
            }
            (Js::Json(Json::Null), _) | (Js::Undefined, _) => {
                return Err(format!("cannot read {name} of nullish value"))
            }
            _ => Js::Host(Host::Method(Box::new(value), name.to_owned())),
        })
    }
    fn call(&mut self, callee: Js, args: Vec<Js>) -> Result<Js> {
        if self.skip > 0 {
            return Ok(Js::Undefined);
        }
        let scope = self.scope;
        let text = |index: usize| -> Result<String> {
            match args.get(index) {
                Some(Js::Json(Json::String(text))) => Ok(text.clone()),
                _ => Err(format!("argument {index} must be a string")),
            }
        };
        let Js::Host(host) = callee else {
            return Err("value is not callable".into());
        };
        Ok(match host {
            Host::NumberFn => number(args.first().map_or(0.0, to_number)),
            Host::StringFn => Js::string(args.first().map_or(String::new(), to_string)),
            Host::BooleanFn => Js::Json(Json::Bool(args.first().is_some_and(Js::truthy))),
            Host::DshHomePath => {
                // `join(resolveDshHome(), ...segments)`: normalized, with the
                // platform's separators.
                let home = scope.facts().home.to_string_lossy().into_owned();
                let segments = (0..args.len()).map(|index| text(index)).collect::<Result<Vec<_>>>()?;
                let parts: Vec<&str> = std::iter::once(home.as_str())
                    .chain(segments.iter().map(String::as_str))
                    .collect();
                Js::string(crate::plugins::fs::paths::join(&parts))
            }
            Host::Method(receiver, method) => match (*receiver, method.as_str()) {
                (Js::Host(Host::Process), "cwd") => Js::string(scope.facts().cwd.clone()),
                (Js::Host(Host::Process), "getBuiltinModule") => match text(0)?.as_str() {
                    "node:path" | "path" => Js::Host(Host::PathModule),
                    "node:module" | "module" => Js::Host(Host::ModuleModule),
                    other => return Err(format!("unsupported builtin module {other}")),
                },
                (Js::Host(Host::Ctx), "get") => {
                    let name = text(0)?;
                    if scope.has(&name) {
                        self.service(&name)?
                    } else {
                        Js::Undefined
                    }
                }
                (Js::Host(Host::JsonNs), "parse") => {
                    Js::Json(serde_json::from_str(&text(0)?).map_err(|e| e.to_string())?)
                }
                (Js::Host(Host::JsonNs), "stringify") => match args.first() {
                    Some(Js::Json(value)) => Js::string(value.to_string()),
                    _ => Js::Undefined,
                },
                (Js::Host(Host::PathModule), "join") => {
                    let mut path = std::path::PathBuf::new();
                    for index in 0..args.len() {
                        path.push(text(index)?);
                    }
                    Js::string(path.to_string_lossy())
                }
                (Js::Host(Host::PathModule), "resolve") => {
                    let mut path = std::path::PathBuf::from(&scope.facts().cwd);
                    for index in 0..args.len() {
                        path.push(text(index)?);
                    }
                    Js::string(path.to_string_lossy())
                }
                (Js::Host(Host::PathModule), "dirname") => {
                    let path = text(0)?;
                    Js::string(
                        std::path::Path::new(&path)
                            .parent()
                            .map_or(path.clone(), |p| p.to_string_lossy().into_owned()),
                    )
                }
                (Js::Host(Host::ModuleModule), "createRequire") => Js::Host(Host::Require),
                (Js::Host(Host::Require), "resolve") => {
                    let spec = text(0)?;
                    Js::string(
                        (scope.facts().resolve_package)(&spec)
                            .ok_or_else(|| format!("cannot resolve package {spec}"))?,
                    )
                }
                (Js::Json(Json::Array(items)), "includes") => {
                    let needle = args.first().cloned().unwrap_or(Js::Undefined).into_json();
                    Js::Json(Json::Bool(items.contains(&needle)))
                }
                (_, method) => return Err(format!("unsupported call {method}()")),
            },
            other => return Err(format!("unsupported callee {other:?}")),
        })
    }
}

fn number(value: f64) -> Js {
    Js::Json(Number::from_f64(value).map_or(Json::Null, Json::Number))
}

fn to_number(value: &Js) -> f64 {
    match value {
        Js::Undefined => f64::NAN,
        Js::Json(Json::Null) => 0.0,
        Js::Json(Json::Bool(flag)) => f64::from(u8::from(*flag)),
        Js::Json(Json::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Js::Json(Json::String(text)) => {
            let trimmed = text.trim();
            if trimmed.is_empty() {
                0.0
            } else {
                trimmed.parse().unwrap_or(f64::NAN)
            }
        }
        _ => f64::NAN,
    }
}

fn to_string(value: &Js) -> String {
    match value {
        Js::Undefined => "undefined".into(),
        Js::Json(Json::String(text)) => text.clone(),
        Js::Json(Json::Null) => "null".into(),
        Js::Json(Json::Number(n)) => {
            let value = n.as_f64().unwrap_or(f64::NAN);
            if value.fract() == 0.0 && value.abs() < 1e21 {
                format!("{}", value as i64)
            } else {
                value.to_string()
            }
        }
        Js::Json(Json::Bool(flag)) => flag.to_string(),
        Js::Json(other) => other.to_string(),
        Js::Host(_) => "[object]".into(),
    }
}

/// `===`: same type and value; objects compare by identity, which the
/// expression subset cannot share, so two object operands are unequal.
fn strict_equal(left: &Js, right: &Js) -> bool {
    match (left, right) {
        (Js::Undefined, Js::Undefined) => true,
        (Js::Json(Json::Number(a)), Js::Json(Json::Number(b))) => a.as_f64() == b.as_f64(),
        (Js::Json(a @ (Json::Null | Json::Bool(_) | Json::String(_))), Js::Json(b)) => a == b,
        _ => false,
    }
}

/// `==`: `null == undefined`, and numeric coercion between primitives.
fn loose_equal(left: &Js, right: &Js) -> bool {
    let nullish = |value: &Js| matches!(value, Js::Undefined | Js::Json(Json::Null));
    if nullish(left) || nullish(right) {
        return nullish(left) && nullish(right);
    }
    match (left, right) {
        (Js::Json(Json::String(a)), Js::Json(Json::String(b))) => a == b,
        (Js::Json(a), Js::Json(b))
            if !a.is_object() && !a.is_array() && !b.is_object() && !b.is_array() =>
        {
            to_number(left) == to_number(right)
        }
        _ => strict_equal(left, right),
    }
}

/// Evaluate one expression in an entry context.
pub fn evaluate(text: &str, scope: &Context) -> Result<Js> {
    evaluate_at(text, scope, scope.base_url())
}

/// Evaluate one expression for an entry that has not started yet: its
/// `disabled` guard sees the services of `scope` and the entry's `base_url`.
pub fn evaluate_at(text: &str, scope: &Context, base_url: Option<&str>) -> Result<Js> {
    let mut parser = Parser {
        text,
        pos: 0,
        scope,
        base_url,
        skip: 0,
    };
    let value = parser.conditional()?;
    parser.skip();
    if !parser.rest().is_empty() {
        return Err(format!("unexpected trailing input {:?}", parser.rest()));
    }
    Ok(value)
}

/// Whether a configuration value is a serialized `!!js` expression.
pub fn is_expression(value: &Json) -> Option<&str> {
    value
        .as_object()
        .and_then(|map| map.get("__jsExpr"))
        .and_then(Json::as_str)
}

/// Replace every `{"__jsExpr": ...}` node of a configuration value
/// (`interpolate` in vendor/loader). `undefined` results drop object keys
/// and become `null` in arrays, as JSON serialization of the result would.
pub fn resolve_tree(value: &Json, scope: &Context) -> Result<Json> {
    Ok(match value {
        Json::Object(map) => {
            if let Some(expr) = is_expression(value) {
                return evaluate(expr, scope)
                    .map(|js| js.into_json())
                    .map_err(|error| format!("{expr}: {error}"));
            }
            let mut out = Map::new();
            for (key, item) in map {
                if let Some(expr) = is_expression(item) {
                    match evaluate(expr, scope).map_err(|error| format!("{expr}: {error}"))? {
                        Js::Undefined => continue,
                        js => {
                            out.insert(key.clone(), js.into_json());
                        }
                    }
                } else {
                    out.insert(key.clone(), resolve_tree(item, scope)?);
                }
            }
            Json::Object(out)
        }
        Json::Array(items) => Json::Array(
            items
                .iter()
                .map(|item| resolve_tree(item, scope))
                .collect::<Result<_>>()?,
        ),
        other => other.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugin_host::{Root, RootFacts};
    use std::collections::HashMap;

    fn root(env: &[(&str, &str)]) -> Context {
        Root::new(RootFacts {
            home: "/home/.dsh".into(),
            cwd: "/work".into(),
            env: env
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect::<HashMap<_, _>>(),
            platform: "darwin",
            resolve_package: Box::new(|spec| Some(format!("/pkg/{spec}"))),
        })
    }

    #[test]
    fn shipped_expressions_evaluate() {
        let ctx = root(&[("DSH_SNAPSHOT", "replay")]);
        let eval = |text: &str| evaluate(text, &ctx).unwrap().into_json();
        assert_eq!(
            eval("process.env.DSH_PERMISSION_MODE ?? 'workspace-write'"),
            "workspace-write"
        );
        assert_eq!(
            eval("(process.env.DSH_PERMISSION_MODE ?? (process.env.DSH_SNAPSHOT === undefined ? 'workspace-write' : 'danger-full-access')) === 'danger-full-access' ? 'never' : 'ask'"),
            "never"
        );
        assert_eq!(eval("!ctx.get('profileContext')"), true);
        assert_eq!(eval("process.platform === 'win32'"), false);
        // `path.join`: on Windows `path.win32.join` respells the rooted home.
        let sessions = if cfg!(windows) { r"\home\.dsh\sessions" } else { "/home/.dsh/sessions" };
        assert_eq!(eval("dshHomePath('sessions')"), sessions);
        // `join` normalizes its segments.
        assert_eq!(eval("dshHomePath('cache/../sessions/.')"), sessions);
        assert_eq!(eval("process.env.DSH_MAX_TOKENS_AS_SUCCESS === undefined ? true : JSON.parse(process.env.DSH_MAX_TOKENS_AS_SUCCESS)"), true);
        assert_eq!(
            eval("Number(process.env.DSH_CONTEXT_WINDOW ?? 1000000)"),
            1000000.0
        );
        assert_eq!(
            eval("process.env.DSH_TELEMETRY_MODE || 'FEEDBACK_ONLY'"),
            "FEEDBACK_ONLY"
        );
        assert_eq!(eval("1 == '1'"), true);
        assert_eq!(eval("1 === '1'"), false);
        assert_eq!(eval("null == undefined"), true);
        assert_eq!(eval("null === undefined"), false);
        assert!(evaluate("require('fs')", &ctx).is_err());
        assert!(evaluate("ctx.webStartup.port", &ctx).is_err());
    }

    #[test]
    fn failed_guard_is_an_error_not_null() {
        let ctx = root(&[]);
        let raw = serde_json::json!({"disabled": {"__jsExpr": "process.env.X.length"}});
        assert!(resolve_tree(&raw, &ctx).is_err());
    }

    #[test]
    fn guards_use_js_truthiness_and_short_circuit() {
        let ctx = root(&[]);
        let eval = |text: &str| evaluate(text, &ctx).map(|value| value.truthy());
        assert_eq!(eval("process"), Ok(true));
        assert_eq!(eval("false && missingName"), Ok(false));
        assert_eq!(eval("true || missingName"), Ok(true));
        assert_eq!(eval("null ?? 0"), Ok(false));
        assert!(eval("true && missingName").is_err());
    }
}
