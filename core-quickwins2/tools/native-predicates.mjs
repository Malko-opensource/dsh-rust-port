import ts from 'typescript';
import {binding, preloadChecker, untyped} from './electron-forwarding-shape.mjs';

const S = ts.SyntaxKind;
const flag = {undefined: 1, null: 2, boolean: 4, number: 8, string: 16, array: 32, object: 64};
const all = 127;
const typeMask = {undefined:flag.undefined, boolean:flag.boolean, number:flag.number, string:flag.string,
  object:flag.null | flag.array | flag.object, function:0, symbol:0, bigint:0};
const unsupported = Symbol('unsupported predicate expression');
function requireShape(ok) { if (!ok) throw unsupported; }
const plainName = /^[A-Za-z_][A-Za-z0-9_]*$/;
const propertyName = /^[A-Za-z_$][A-Za-z0-9_$]*$/;
// A JSON primitive can be boxed, and a JSON object inherits Object.prototype.
// For these keys an absent own property is not equivalent to JS undefined.
const inherited = new Set([Object, String, Number, Boolean, Array]
  .flatMap(type => Object.getOwnPropertyNames(type.prototype)));
const domain = 'JSON.parse values or omitted/undefined argument, unmodified standard intrinsics; no host objects or accessors';
const fieldKey = key => propertyName.test(key) && !inherited.has(key);
const units = text => '&[' + Array.from({length: text.length}, (_, i) => text.charCodeAt(i)).join(', ') + ']';
const supportedNumber = n => Number.isFinite(n) && !Object.is(n, -0) ? String(n) + 'f64' : undefined;

function narrow(facts, key, allowed) {
  return new Map(facts).set(key, (facts.get(key) ?? all) & allowed);
}
function either(a, b) {
  const result = new Map();
  for (const [k,v] of a) if (b.has(k)) result.set(k, v | b.get(k));
  return result;
}
function inverse(x) { return {code: '!(' + x.code + ')', yes: x.no, no: x.yes}; }
export function predicateCandidates(file) {
  const result = [];
  for (const stmt of file.statements) {
    if (ts.isFunctionDeclaration(stmt) && stmt.body && stmt.name)
      result.push({name:stmt.name.text, fn:stmt, owner:stmt.name});
    if (!ts.isVariableStatement(stmt) || !(stmt.declarationList.flags & ts.NodeFlags.Const)) continue;
    for (const decl of stmt.declarationList.declarations) {
      const fn = untyped(decl.initializer);
      if (ts.isIdentifier(decl.name) && fn && (ts.isArrowFunction(fn) || ts.isFunctionExpression(fn)))
        result.push({name:decl.name.text, fn, owner:decl.name});
    }
  }
  return result;
}
function builtin(id, name, checker) {
  return ts.isIdentifier(id) && id.text === name && !binding(id, checker);
}

function compile(file, candidate, checker, hooks = {}) {
  const {fn, name, owner} = candidate;
  requireShape(plainName.test(name) && checker.getSymbolAtLocation(owner)?.declarations?.length === 1 &&
    !fn.asteriskToken && !fn.modifiers?.some(m => m.kind === S.AsyncKeyword || m.kind === S.DeclareKeyword) &&
    (hooks.parameterList ? fn.parameters.length >= 2 : fn.parameters.length === 1));
  const param = fn.parameters[0], env = new Map();
  requireShape(!ts.getDecorators(fn)?.length);
  for(const [index,p] of fn.parameters.entries()){
    requireShape(ts.isIdentifier(p.name) && p.name.text !== 'this' && !p.initializer && !p.dotDotDotToken && !p.modifiers &&
      (!hooks.parameterList||checker.getSymbolAtLocation(p.name)?.declarations?.length===1));
    env.set(p,{code:hooks.parameterList?'args.get('+index+').copied().flatten()':'value',key:hooks.parameterList?'v'+index:'v'});
  }
  const lines = [], features = new Set(), keys = new Set(), literals = [];
  let local = 0, checks = 0;
  const feature = name => { features.add(name); checks++; };
  function readField(base, key, optional, facts) {
    requireShape(fieldKey(key));
    keys.add(key);
    const method = optional || !((facts.get(base.key) ?? all) & (flag.null | flag.undefined))
      ? 'field' : 'required_field';
    const code = method + '(' + base.code + ', "' + key + '", ' + units(key) + ')' + (method === 'field' ? '' : '?');
    return {code, key:base.key + '.' + key};
  }
  function value(node, facts) {
    const n = untyped(node);
    if (ts.isIdentifier(n)) {
      const stored = env.get(binding(n, checker)); requireShape(stored); return stored;
    }
    if (ts.isPropertyAccessExpression(n) || ts.isElementAccessExpression(n)) {
      // a?.b.c short-circuits the entire chain. Independent field reads would
      // throw on the missing intermediate, so reject an unparenthesized tail.
      requireShape(!(n.flags & ts.NodeFlags.OptionalChain) || !!n.questionDotToken);
      const key = ts.isPropertyAccessExpression(n) && ts.isIdentifier(n.name) ? n.name.text :
        ts.isElementAccessExpression(n) && ts.isStringLiteralLike(n.argumentExpression) ? n.argumentExpression.text : undefined;
      requireShape(key !== undefined);
      return readField(value(n.expression, facts), key, !!n.questionDotToken, facts);
    }
    throw unsupported;
  }
  function test(code, facts, subject, mask) {
    return subject ? {code, yes:narrow(facts,subject.key,mask), no:narrow(facts,subject.key,all & ~mask)}
      : {code,yes:facts,no:facts};
  }
  function literal(n) {
    n = untyped(n);
    if (n.kind === S.NullKeyword) return {kind:'null'};
    if (builtin(n,'undefined',checker)) return {kind:'undefined'};
    if (n.kind === S.TrueKeyword || n.kind === S.FalseKeyword) return {kind:'boolean',raw:n.kind === S.TrueKeyword};
    if (ts.isStringLiteralLike(n)) return {kind:'string',raw:n.text};
    const neg = ts.isPrefixUnaryExpression(n) && n.operator === S.MinusToken;
    const numeric = neg ? untyped(n.operand) : n;
    if (ts.isNumericLiteral(numeric)) {
      const num = Number(numeric.text) * (neg ? -1 : 1);
      // strict numeric equality treats positive and negative zero alike.
      if (supportedNumber(num === 0 ? 0 : num)) return {kind:'number',raw:num === 0 ? 0 : num};
    }
  }
  function compare(x, y, facts, op) {
    const a = literal(x), b = literal(y);
    requireShape(Boolean(a) !== Boolean(b));
    const l = a ?? b, n = untyped(a ? y : x);
    const loose = op === S.EqualsEqualsToken || op === S.ExclamationEqualsToken;
    const negate = op === S.ExclamationEqualsEqualsToken || op === S.ExclamationEqualsToken;
    let pred;
    if (ts.isTypeOfExpression(n)) {
      requireShape(l.kind === 'string' && !loose);
      const v = value(n.expression, facts), mask = Object.hasOwn(typeMask,l.raw) ? typeMask[l.raw] : 0;
      feature('typeof');
      pred = test('kind_in(' + v.code + ', ' + mask + ')', facts, v, mask);
    } else {
      const v = value(n, facts);
      if (loose || l.kind === 'null' || l.kind === 'undefined') {
        requireShape(l.kind === 'null' || l.kind === 'undefined');
        const mask = loose ? flag.null|flag.undefined : flag[l.kind];
        feature('nullish');
        pred = test('kind_in(' + v.code + ', ' + mask + ')', facts, v, mask);
      } else {
        feature('literal');
        literals.push(l.raw);
        const code = l.kind === 'string' ? 'text_is(' + v.code + ', ' + units(l.raw) + ')' :
          l.kind === 'boolean' ? v.code + '.and_then(JsonRef::boolean) == Some(' + l.raw + ')' :
          v.code + '.and_then(JsonRef::number) == Some(' + supportedNumber(l.raw) + ')';
        pred = {code:'(' + code + ')',yes:narrow(facts,v.key,flag[l.kind]),no:facts};
      }
    }
    return negate ? inverse(pred) : pred;
  }
  function numeric(n, facts) {
    n = untyped(n);
    const l = literal(n);
    if (l?.kind === 'number') return supportedNumber(l.raw);
    if (ts.isPropertyAccessExpression(n) && !n.questionDotToken && n.name.text === 'length') {
      const v = value(n.expression,facts), mask = facts.get(v.key) ?? all;
      requireShape(mask === flag.array || mask === flag.string);
      feature('length');
      return mask === flag.array ? v.code + '.and_then(JsonRef::items).expect("array guard").len() as f64'
        : v.code + '.and_then(JsonRef::text).expect("string guard").0.len() as f64';
    }
    const v = value(n,facts);
    requireShape(facts.get(v.key) === flag.number);
    return v.code + '.and_then(JsonRef::number).expect("numeric guard")';
  }
  function bool(node, facts) {
    const n = untyped(node);
    if (n.kind === S.TrueKeyword || n.kind === S.FalseKeyword)
      return test(n.kind === S.TrueKeyword ? 'true' : 'false', facts);
    const linked = hooks.boolean?.(context,n,facts);
    if (linked) { feature('predicate-consumer'); return linked; }
    if (ts.isPrefixUnaryExpression(n) && n.operator === S.ExclamationToken) return inverse(bool(n.operand,facts));
    if (ts.isBinaryExpression(n)) {
      const op = n.operatorToken.kind;
      if (op === S.AmpersandAmpersandToken || op === S.BarBarToken) {
        const and = op === S.AmpersandAmpersandToken;
        const a = bool(n.left,facts), b = bool(n.right,and ? a.yes : a.no);
        return {code:'(' + a.code + (and ? ' && ' : ' || ') + b.code + ')',
          yes:and ? b.yes : either(a.yes,b.yes), no:and ? either(a.no,b.no) : b.no};
      }
      const relational = new Map([[S.LessThanToken,'<'], [S.LessThanEqualsToken,'<='],
        [S.GreaterThanToken,'>'], [S.GreaterThanEqualsToken,'>=']]);
      if (relational.has(op)) {
        requireShape(!(literal(n.left) && literal(n.right)));
        const a = numeric(n.left,facts), b = numeric(n.right,facts);
        feature('numeric-order');
        return test('((' + a + ') ' + relational.get(op) + ' (' + b + '))',facts);
      }
      if (op === S.InKeyword) {
        const k = untyped(n.left), v = value(n.right,facts);
        requireShape(ts.isStringLiteralLike(k) && fieldKey(k.text) && !((facts.get(v.key) ?? all) & ~(flag.array|flag.object)));
        feature('in'); keys.add(k.text);
        return test('field(' + v.code + ', "' + k.text + '", ' + units(k.text) + ').is_some()', facts);
      }
      requireShape([S.EqualsEqualsEqualsToken,S.ExclamationEqualsEqualsToken,S.EqualsEqualsToken,S.ExclamationEqualsToken].includes(op));
      return compare(n.left,n.right,facts,op);
    }
    if (ts.isCallExpression(n) && !n.questionDotToken && ts.isPropertyAccessExpression(n.expression) &&
        !n.expression.questionDotToken && n.arguments.length === 1) {
      const recv = n.expression.expression, method = n.expression.name.text;
      if (builtin(recv,'Array',checker) && method === 'isArray') {
        const v = value(n.arguments[0],facts);
        feature('Array.isArray');
        return test('kind_in(' + v.code + ', ' + flag.array + ')', facts, v, flag.array);
      }
      if (builtin(recv,'Number',checker) && ['isFinite','isInteger','isSafeInteger'].includes(method)) {
        const v = value(n.arguments[0],facts);
        feature('Number.' + method);
        const check = {isFinite:'n.is_finite()',isInteger:'n.is_finite() && n.fract() == 0.0',
          isSafeInteger:'n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0'}[method];
        return {code:v.code + '.and_then(JsonRef::number).is_some_and(|n| ' + check + ')',yes:narrow(facts,v.key,flag.number),no:facts};
      }
      if (method === 'every') {
        const v = value(recv,facts), inner = untyped(n.arguments[0]);
        requireShape(facts.get(v.key) === flag.array && ts.isArrowFunction(inner) && !ts.isBlock(inner.body) &&
          !inner.modifiers?.length && inner.parameters.length === 1);
        const p = inner.parameters[0]; requireShape(ts.isIdentifier(p.name) && !p.initializer && !p.dotDotDotToken && !p.modifiers);
        const id = 'item_' + local++;
        env.set(p,{key:id,code:'Some(' + id + ')'});
        const innerCode = bool(inner.body,facts).code;
        env.delete(p);
        feature('Array.every');
        return test('every(' + v.code + ', |' + id + '| Ok(' + innerCode + '))?', facts);
      }
    }
    throw unsupported;
  }
  function alias(declaration, v) {
    const code = 'slot_' + local++;
    lines.push('let ' + code + ' = ' + v.code + ';');
    env.set(declaration,{key:v.key,code});
  }
  function constant(s, facts) {
    requireShape((s.declarationList.flags & ts.NodeFlags.BlockScoped) === ts.NodeFlags.Const &&
      !(s.declarationList.flags & ts.NodeFlags.Using));
    for (const decl of s.declarationList.declarations) {
      requireShape(decl.initializer);
      const v = value(decl.initializer,facts);
      if (ts.isIdentifier(decl.name)) alias(decl,v);
      else {
        requireShape(ts.isObjectBindingPattern(decl.name) && decl.name.elements.length &&
          !((facts.get(v.key) ?? all) & (flag.null|flag.undefined)));
        for (const elem of decl.name.elements) {
          const field = elem.propertyName ?? elem.name;
          requireShape(!elem.dotDotDotToken && !elem.initializer && ts.isIdentifier(elem.name) &&
            (ts.isIdentifier(field) || ts.isStringLiteralLike(field)));
          alias(elem,readField(v,field.text,false,facts));
        }
      }
    }
  }
  function shorthand(node) {
    const decl = checker.getShorthandAssignmentValueSymbol(node)?.declarations?.[0];
    const stored = env.get(decl);
    requireShape(stored);
    return stored;
  }
  const context = {bool, value, numeric, literal, shorthand, readField, requireShape, flag, narrow, units, fieldKey, feature, builtin, checker, all};
  function returned(node, facts) {
    if (hooks.result) return hooks.result(context,node,facts);
    requireShape(node);
    const result = bool(node,facts);
    hooks.flow?.(result);
    return result.code;
  }
  const initial = new Map();
  if (ts.isBlock(fn.body)) {
    let facts = initial;
    const stmts = fn.body.statements;
    for (const s of stmts.slice(0,-1)) {
      if (ts.isVariableStatement(s)) { constant(s,facts); continue; }
      requireShape(ts.isIfStatement(s) && !s.elseStatement);
      const branch = ts.isBlock(s.thenStatement) && s.thenStatement.statements.length === 1 ? s.thenStatement.statements[0] : s.thenStatement;
      requireShape(ts.isReturnStatement(branch));
      const cond = hooks.condition?.(context,s.expression,facts) ?? bool(s.expression,facts);
      const result = returned(branch.expression,cond.yes);
      lines.push('if ' + cond.code + ' { return Ok(' + result + '); }');
      facts = cond.no;
    }
    const last = stmts.at(-1);
    requireShape(last && ts.isReturnStatement(last));
    lines.push('Ok(' + returned(last.expression,facts) + ')');
  } else lines.push('Ok(' + returned(fn.body,initial) + ')');
  requireShape(checks > 0 || hooks.result);
  return {name,symbol:'f_' + name,start:fn.getStart(file),line:1+file.getLineAndCharacterOfPosition(fn.getStart(file)).line,
    ...(hooks.parameterList?{parameters:fn.parameters.map(p=>({name:p.name.text,type:p.type?.getText(file)??null}))}:
      {param:param.name.text,sourceInput:param.type?.getText(file)??null}),sourceResult:fn.type?.getText(file) ?? null,
    domain,features:[...features].sort(),fields:[...keys].sort(),literals:[...new Set(literals)],
    code:'pub fn f_' + name + (hooks.parameterList?"<'a>(args: &[Option<JsonRef<'a>>])":"(value: Option<JsonRef<'_>>)") + " -> Result<" + (hooks.resultType ?? "bool") + ", PredicateError> {\n" +
      lines.map(l=>'    ' + l).join('\n') + '\n}'};
}

// Other native source rules can extend expression/return lowering without
// weakening the binding, control-flow or data-domain checks above.
export function tryPredicateBody(file, candidate, checker, hooks) {
  try { return compile(file,candidate,checker,hooks); }
  catch (error) { if (error !== unsupported) throw error; }
}

const support = `use crate::wire::JsonKind;
use crate::wire_json::JsonRef;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PredicateError {
    pub receiver: &'static str,
    pub property: &'static str,
}
impl std::fmt::Display for PredicateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Cannot read properties of {} (reading '{}')", self.receiver, self.property)
    }
}
impl std::error::Error for PredicateError {}

pub(crate) fn kind_in(value: Option<JsonRef<'_>>, mask: u8) -> bool {
    let flag = match value.map(JsonRef::kind) {
        None => 1, Some(JsonKind::Null) => 2, Some(JsonKind::Bool) => 4,
        Some(JsonKind::Number) => 8, Some(JsonKind::Text) => 16,
        Some(JsonKind::Array) => 32, Some(JsonKind::Object) => 64,
    };
    flag & mask != 0
}
pub(crate) fn text_is(value: Option<JsonRef<'_>>, units: &[u16]) -> bool {
    value.and_then(JsonRef::text).is_some_and(|text| text.0.as_slice() == units)
}
pub(crate) fn field<'a>(value: Option<JsonRef<'a>>, _name: &str, key: &[u16]) -> Option<JsonRef<'a>> {
    value.and_then(|v| v.field(key))
}
pub(crate) fn required_field<'a>(value: Option<JsonRef<'a>>, name: &'static str, key: &[u16]) -> Result<Option<JsonRef<'a>>, PredicateError> {
    match value.map(JsonRef::kind) {
        None => Err(PredicateError {receiver: "undefined", property: name}),
        Some(JsonKind::Null) => Err(PredicateError {receiver: "null", property: name}),
        _ => Ok(field(value, name, key)),
    }
}
pub(crate) fn every(value: Option<JsonRef<'_>>, mut check: impl FnMut(JsonRef<'_>) -> Result<bool, PredicateError>) -> Result<bool, PredicateError> {
    for item in value.and_then(JsonRef::items).expect("Array.isArray guard") {
        if !check(item)? { return Ok(false); }
    }
    Ok(true)
}
`;

export function nativePredicates(sources, {eligible=sources, occupied=new Map()}={}) {
  const files = new Map(), modules = new Map();
  const coverage = {inputFiles:0, invalidSyntax:0, nonModules:0, filesScanned:0,
    namedUnary:0, supported:0, duplicates:0, emitted:0, filesEmitted:0, features:{}};
  for (const path of eligible.keys()) {
    if (!sources.has(path) || !/\.[cm]?tsx?$/.test(path) || /\.d\.[cm]?ts$/.test(path)) continue;
    coverage.inputFiles++;
    const raw = sources.get(path);
    const file = ts.createSourceFile(path,raw.toString(),ts.ScriptTarget.Latest,true);
    if (file.parseDiagnostics.length) { coverage.invalidSyntax++; continue; }
    if (!ts.isExternalModule(file)) { coverage.nonModules++; continue; }
    files.set(path,file);
  }
  const checker = preloadChecker(files);
  for (const [path,file] of files) {
    coverage.filesScanned++;
    const functions = [], codes = [];
    for (const candidate of predicateCandidates(file)) {
      if (candidate.fn.parameters.length !== 1) continue;
      coverage.namedUnary++;
      let lowered;
      try { lowered = compile(file,candidate,checker); }
      catch (error) { if (error !== unsupported) throw error; continue; }
      coverage.supported++;
      if (occupied.get(path)?.has(candidate.name)) { coverage.duplicates++; continue; }
      const {code,...metadata} = lowered;
      functions.push(metadata); codes.push(code); coverage.emitted++;
      for (const f of metadata.features) coverage.features[f] = (coverage.features[f] ?? 0) + 1;
    }
    if (functions.length) modules.set(path,{functions,rust:'#![allow(non_snake_case, unused_parens)]\nuse super::*;\n\n' + codes.join('\n\n') + '\n'});
  }
  coverage.filesEmitted = modules.size;
  return {modules,coverage,support};
}
