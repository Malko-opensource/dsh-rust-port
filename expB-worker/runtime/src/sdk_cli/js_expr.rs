//! Evaluates the `!!js` scalar expressions that profile patches carry.
//!
//! The original loader evaluates each expression as JavaScript with `process`,
//! `ctx`, `dshHomePath`, `JSON` and `baseUrl` in scope. Shipped bundles and
//! snapshot patches use a small expression subset: environment reads, the
//! process directory and platform, `??`/`||`/`&&`, equality, the conditional
//! operator, `JSON.parse`, `Array#includes`, and the `node:path` and
//! `node:module` helpers that locate packaged files. Anything outside that
//! subset is reported as unsupported instead of guessed.
use serde_json::{Map, Number, Value as Json};
use std::collections::HashMap;

/// A JavaScript value restricted to what the supported subset can produce.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Js {
    Undefined,
    Json(Json),
    /// A builtin object or bound function reachable from the scope.
    Host(Host),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Host {
    Process,
    Env,
    Ctx,
    JsonNs,
    PathModule,
    ModuleModule,
    Require,
    Method(Box<Js>, String),
    DshHomePath,
}

/// Facts an expression may read.
pub(crate) struct Scope<'a> {
    pub env: &'a HashMap<String, String>,
    pub cwd: &'a str,
    pub home: &'a str,
    pub profile: &'a str,
    pub platform: &'a str,
    /// Resolve a bare package specifier (`@scope/name/package.json`) to a path.
    pub resolve_package: &'a dyn Fn(&str) -> Option<String>,
}

impl Js {
    fn truthy(&self) -> bool {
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
    pub(crate) fn into_json(self) -> Json {
        match self {
            Js::Json(value) => value,
            _ => Json::Null,
        }
    }
}

struct Parser<'s, 'a> {
    text: &'s str,
    pos: usize,
    scope: &'s Scope<'a>,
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
            let negate = if self.eat("===") || self.eat("==") {
                false
            } else if self.eat("!==") || self.eat("!=") {
                true
            } else {
                return Ok(left);
            };
            let right = self.unary()?;
            let equal = match (&left, &right) {
                (Js::Undefined, Js::Undefined) => true,
                (Js::Json(a), Js::Json(b)) => a == b,
                _ => false,
            };
            left = Js::Json(Json::Bool(equal != negate));
        }
    }
    fn unary(&mut self) -> Result<Js> {
        if self.eat("!") {
            let value = self.unary()?;
            return Ok(Js::Json(Json::Bool(!value.truthy())));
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
            "process" => Js::Host(Host::Process),
            "ctx" => Js::Host(Host::Ctx),
            "JSON" => Js::Host(Host::JsonNs),
            "dshHomePath" => Js::Host(Host::DshHomePath),
            // The patch file URL only selects the resolution base; packaged
            // resolution is independent of it.
            "baseUrl" => Js::string("file:///"),
            other => return Err(format!("unsupported identifier {other}")),
        })
    }
    fn member(&mut self, value: Js, name: &str) -> Result<Js> {
        if self.skip > 0 {
            return Ok(Js::Undefined);
        }
        let scope = self.scope;
        Ok(match (&value, name) {
            (Js::Host(Host::Process), "env") => Js::Host(Host::Env),
            (Js::Host(Host::Process), "platform") => Js::string(scope.platform),
            (Js::Host(Host::Env), key) => scope
                .env
                .get(key)
                .map_or(Js::Undefined, |text| Js::string(text.clone())),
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
            Host::DshHomePath => {
                let mut path = std::path::PathBuf::from(scope.home);
                for index in 0..args.len() {
                    path.push(text(index)?);
                }
                Js::string(path.to_string_lossy())
            }
            Host::Method(receiver, method) => match (*receiver, method.as_str()) {
                (Js::Host(Host::Process), "cwd") => Js::string(scope.cwd),
                (Js::Host(Host::Process), "getBuiltinModule") => match text(0)?.as_str() {
                    "node:path" | "path" => Js::Host(Host::PathModule),
                    "node:module" | "module" => Js::Host(Host::ModuleModule),
                    other => return Err(format!("unsupported builtin module {other}")),
                },
                (Js::Host(Host::Ctx), "get") => match text(0)?.as_str() {
                    "profileContext" => {
                        let mut map = Map::new();
                        map.insert("name".into(), Json::String(scope.profile.into()));
                        Js::Json(Json::Object(map))
                    }
                    _ => Js::Undefined,
                },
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
                    let mut path = std::path::PathBuf::from(scope.cwd);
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
                        (scope.resolve_package)(&spec)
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

/// Evaluate one expression.
pub(crate) fn evaluate(text: &str, scope: &Scope<'_>) -> Result<Js> {
    let mut parser = Parser {
        text,
        pos: 0,
        scope,
        skip: 0,
    };
    let value = parser.conditional()?;
    parser.skip();
    if !parser.rest().is_empty() {
        return Err(format!("unexpected trailing input {:?}", parser.rest()));
    }
    Ok(value)
}

/// Replace every `{"__jsExpr": ...}` node of a configuration value. A failed
/// expression keeps its source text in `errors` and evaluates to `null`.
pub(crate) fn resolve_tree(value: &Json, scope: &Scope<'_>, errors: &mut Vec<String>) -> Json {
    match value {
        Json::Object(map) => {
            if let Some(Json::String(expr)) = map.get("__jsExpr") {
                return match evaluate(expr, scope) {
                    Ok(Js::Undefined) => Json::Null,
                    Ok(js) => js.into_json(),
                    Err(error) => {
                        errors.push(format!("{expr}: {error}"));
                        Json::Null
                    }
                };
            }
            Json::Object(
                map.iter()
                    .map(|(k, v)| (k.clone(), resolve_tree(v, scope, errors)))
                    .collect(),
            )
        }
        Json::Array(items) => Json::Array(
            items
                .iter()
                .map(|item| resolve_tree(item, scope, errors))
                .collect(),
        ),
        other => other.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scope_with<'a>(
        env: &'a HashMap<String, String>,
        resolve: &'a dyn Fn(&str) -> Option<String>,
    ) -> Scope<'a> {
        Scope {
            env,
            cwd: "/work",
            home: "/home/.dsh",
            profile: "sdk",
            platform: "darwin",
            resolve_package: resolve,
        }
    }

    #[test]
    fn shipped_expressions_evaluate() {
        let mut env = HashMap::new();
        env.insert("DSH_SNAPSHOT".to_owned(), "replay".to_owned());
        let resolve = |spec: &str| Some(format!("/pkg/{spec}"));
        let scope = scope_with(&env, &resolve);
        let eval = |text: &str| evaluate(text, &scope).unwrap().into_json();
        assert_eq!(
            eval("process.env.DSH_PERMISSION_MODE ?? 'workspace-write'"),
            "workspace-write"
        );
        assert_eq!(
            eval("(process.env.DSH_PERMISSION_MODE ?? (process.env.DSH_SNAPSHOT === undefined ? 'workspace-write' : 'danger-full-access')) === 'danger-full-access' ? 'never' : 'ask'"),
            "never"
        );
        assert_eq!(eval("!ctx.get('profileContext')"), false);
        assert_eq!(eval("process.platform === 'win32'"), false);
        assert_eq!(eval("dshHomePath('sessions')"), "/home/.dsh/sessions");
        assert_eq!(eval("process.env.DSH_MAX_TOKENS_AS_SUCCESS === undefined ? true : JSON.parse(process.env.DSH_MAX_TOKENS_AS_SUCCESS)"), true);
        assert_eq!(eval("ctx.get('profileContext')?.name === 'desktop' && ['darwin', 'win32'].includes(process.platform) ? process.platform : null"), Json::Null);
        assert_eq!(
            eval("process.getBuiltinModule('node:path').join(process.getBuiltinModule('node:path').dirname(process.getBuiltinModule('node:module').createRequire(baseUrl).resolve('@x/y/package.json')), 'skills')"),
            "/pkg/@x/y/skills"
        );
        assert_eq!(
            eval("process.env.DSH_TELEMETRY_MODE || 'FEEDBACK_ONLY'"),
            "FEEDBACK_ONLY"
        );
        assert!(evaluate("require('fs')", &scope).is_err());
    }
}
