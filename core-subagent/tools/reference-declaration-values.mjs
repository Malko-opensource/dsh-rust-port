import ts from 'typescript';
import { Script } from 'node:vm';
import { isDeepStrictEqual } from 'node:util';
import { referenceBytes } from './reference-values.mjs';

const S = ts.SyntaxKind;
const infix = new Set([
  S.PlusToken, S.MinusToken, S.AsteriskToken, S.SlashToken, S.PercentToken, S.AsteriskAsteriskToken,
  S.BarToken, S.AmpersandToken, S.CaretToken, S.LessThanLessThanToken, S.GreaterThanGreaterThanToken,
  S.GreaterThanGreaterThanGreaterThanToken, S.EqualsEqualsEqualsToken, S.ExclamationEqualsEqualsToken,
  S.AmpersandAmpersandToken, S.BarBarToken,
]);
const prefix = new Set([S.PlusToken, S.MinusToken, S.TildeToken, S.ExclamationToken]);
const ambiguous = Symbol('ambiguous binding');

function setUnique(table, key, value) {
  table.set(key, table.has(key) ? ambiguous : value);
}

// Only select original value declarations. A sibling declarator in the same
// statement can initialize an unrelated service, so copying its whole statement
// is unsafe. A plain export list can precede the binding that it publishes.
function selectDeclarations(file, names, localOnly) {
  const locals = new Map(), exports = new Map();
  const fail = reason => { throw Error(file.fileName + ': ' + reason); };
  const modifiers = (s, kind) => s.modifiers?.some(m => m.kind === kind);
  function declare(name, value) {
    if (!name) return;
    if (ts.isIdentifier(name)) setUnique(locals, name.text, value);
    else if (ts.isBindingPattern(name)) {
      for (const element of name.elements) if (ts.isBindingElement(element)) declare(element.name, null);
    }
  }
  for (const s of file.statements) {
    if (ts.isVariableStatement(s)) {
      const isConst = (s.declarationList.flags & ts.NodeFlags.BlockScoped) === ts.NodeFlags.Const &&
        !s.modifiers?.some(m => m.kind !== S.ExportKeyword);
      for (const d of s.declarationList.declarations) {
        declare(d.name, isConst && ts.isIdentifier(d.name) && d.initializer && !d.exclamationToken
          ? { name:d.name.text, expr:d.initializer } : null);
        if (modifiers(s, S.ExportKeyword) && ts.isIdentifier(d.name)) setUnique(exports, d.name.text, d.name.text);
      }
    } else if (ts.isExportDeclaration(s)) {
      if (s.isTypeOnly) continue;
      if (s.exportClause && ts.isNamedExports(s.exportClause)) {
        for (const e of s.exportClause.elements) if (!e.isTypeOnly) {
          setUnique(exports, e.name.text, s.moduleSpecifier ? null : (e.propertyName ?? e.name).text);
        }
      } else if (s.exportClause) setUnique(exports, s.exportClause.name.text, null);
    } else if (ts.isExportAssignment(s) && !s.isExportEquals) {
      setUnique(exports, 'default', { name:null, expr:s.expression });
    } else if (ts.isImportDeclaration(s) && s.importClause) {
      declare(s.importClause.name, null);
      const list = s.importClause.namedBindings;
      if (list && ts.isNamedImports(list)) for (const e of list.elements) declare(e.name, null);
      else if (list) declare(list.name, null);
    } else if (!ts.isInterfaceDeclaration(s) && !ts.isTypeAliasDeclaration(s)) {
      declare(s.name, null);
      if (modifiers(s, S.ExportKeyword)) {
        if (modifiers(s, S.DefaultKeyword)) setUnique(exports, 'default', null);
        else if (s.name && ts.isIdentifier(s.name)) setUnique(exports, s.name.text, null);
      }
    }
  }
  let defaultName = '__reference_default';
  while (locals.has(defaultName)) defaultName += '_';
  const selected = new Set();
  function visit(d) {
    if (selected.has(d)) return;
    function walk(n) {
      if (ts.isStringLiteralLike(n) || ts.isNumericLiteral(n) || n.kind === S.TrueKeyword || n.kind === S.FalseKeyword) return;
      if (ts.isIdentifier(n)) {
        const dep = locals.get(n.text);
        if (!dep || dep === ambiguous || dep.expr.end >= d.expr.getStart(file)) {
          fail('missing or non-preceding immutable dependency ' + n.text);
        }
        visit(dep);
      } else if (ts.isParenthesizedExpression(n) || ts.isAsExpression(n) || ts.isSatisfiesExpression(n) || ts.isTypeAssertionExpression(n)) {
        walk(n.expression);
      } else if (ts.isPrefixUnaryExpression(n) && prefix.has(n.operator)) {
        walk(n.operand);
      } else if (ts.isBinaryExpression(n) && infix.has(n.operatorToken.kind)) {
        walk(n.left);
        walk(n.right);
      } else if (ts.isConditionalExpression(n)) {
        walk(n.condition);
        walk(n.whenTrue);
        walk(n.whenFalse);
      } else {
        fail('cannot isolate runtime operand ' + S[n.kind]);
      }
    }
    walk(d.expr);
    selected.add(d);
  }
  const bindings = names.map(name => {
    const e = localOnly ? name : exports.get(name);
    const d = typeof e === 'string' ? locals.get(e) : e;
    if (!d || d === ambiguous) fail('missing or ambiguous exported primitive ' + name);
    visit(d);
    return d.name ?? defaultName;
  });
  const printer = ts.createPrinter({ removeComments:true });
  const code = [...selected].sort((a,b) => a.expr.pos - b.expr.pos).map(d =>
    'const ' + (d.name ?? defaultName) + ' = (' + printer.printNode(ts.EmitHint.Expression, d.expr, file) + ');');
  // End with an array expression, returning values through vm.Script completion.
  code.push('[' + bindings.join(',') + '];');
  return code.join('\n');
}

function encode(value) {
  if (typeof value === 'boolean') return value;
  if (typeof value === 'string') return Array.from({length:value.length}, (_,i) => value.charCodeAt(i));
  if (typeof value !== 'number') throw Error('source returned a non-primitive declaration');
  if (Number.isNaN(value)) return 'nan';
  const bits = Buffer.alloc(8);
  bits.writeDoubleBE(value);
  return bits.toString('hex');
}

export function declarationReferenceSource(path, source, names, {localOnly=false}={}) {
  const file = ts.createSourceFile(path, source, ts.ScriptTarget.Latest, true);
  if (file.parseDiagnostics.length || !ts.isExternalModule(file)) throw Error('invalid pinned module: ' + path);
  const selected = selectDeclarations(file, names, localOnly);
  return ts.transpileModule(selected, {
    fileName:'declarations.ts',
    compilerOptions:{target:ts.ScriptTarget.ES2024, module:ts.ModuleKind.None, moduleDetection:ts.ModuleDetectionKind.Legacy},
  }).outputText;
}

export function declarationReference(path, source, names, options) {
  const js = declarationReferenceSource(path, source, names, options);
  const values = new Script('"use strict";\n' + js, {filename:path}).runInNewContext(Object.create(null), {
    contextCodeGeneration:{strings:false, wasm:false},
  });
  if (!Array.isArray(values) || values.length !== names.length) throw Error('source value count differs: ' + path);
  return Array.from(values, encode);
}

function validate(rows) {
  const paths = new Set(), modules = new Set();
  for (const row of rows) {
    if (typeof row.path !== 'string' || typeof row.module !== 'string' || paths.has(row.path) || modules.has(row.module) ||
        !/^[a-z][a-z0-9_]*$/.test(row.module) || ['self','super','crate'].includes(row.module)) {
      throw Error('invalid or duplicate partial scalar module');
    }
    paths.add(row.path);
    modules.add(row.module);
    if (!row.exports?.length) throw Error('missing partial scalar declarations in ' + row.path);
    const names = new Set(), symbols = new Set();
    for (const v of row.exports) {
      if (typeof v.name !== 'string' || typeof v.rust !== 'string' || !/^C_[A-Za-z_][A-Za-z0-9_]*$/.test(v.rust)
          || names.has(v.name) || symbols.has(v.rust)) throw Error('invalid or duplicate export in ' + row.path);
      names.add(v.name);
      symbols.add(v.rust);
    }
  }
}

function rustText(value) {
  if (!value.isWellFormed()) throw Error('invalid Unicode in Rust probe identifier');
  return '"' + [...value].map(ch => {
    if (ch === '"' || ch === '\\') return '\\' + ch;
    const cp = ch.codePointAt(0);
    return cp < 32 || cp === 127 ? '\\u{' + cp.toString(16) + '}' : ch;
  }).join('') + '"';
}

export function declarationValueProbe(rows) {
  validate(rows);
  const groups = rows.map((row, i) => [
    'fn group_' + i + '(out: &mut Vec<Value>) {',
    '    use ported_runtime::scalar_declarations::r#' + row.module + ' as source;',
    '    let path = ' + rustText(row.path) + ';',
    ...row.exports.map(v => '    put(out, path, ' + rustText(v.name) + ', source::' + v.rust + ');'),
    '}',
  ].join('\n'));
  return [
    '// Generated from the manifest. Read compiled Rust values using their actual types.',
    'use serde_json::{json, Value};',
    'trait Primitive { fn encode(self) -> Value; }',
    'impl Primitive for bool { fn encode(self) -> Value { Value::Bool(self) } }',
    'impl Primitive for &[u16] { fn encode(self) -> Value { json!(self) } }',
    'impl Primitive for f64 { fn encode(self) -> Value {',
    '    Value::String(if self.is_nan() { "nan".into() } else { format!("{:016x}", self.to_bits()) })',
    '} }',
    'fn put(out: &mut Vec<Value>, path: &str, name: &str, value: impl Primitive) {',
    '    out.push(json!([path, name, value.encode()]));',
    '}',
    ...groups,
    'fn main() {',
    '    let mut out: Vec<Value> = Vec::new();',
    ...rows.map((_,i) => '    group_' + i + '(&mut out);'),
    '    println!("{}", Value::Array(out));',
    '}', '',
  ].join('\n');
}

export async function compareDeclarationValues(rows, run, read = referenceBytes) {
  validate(rows);
  const expected = [];
  for (const row of rows) {
    const names = row.exports.map(v => v.name);
    const values = declarationReference(row.path, read(row).toString('utf8'), names);
    for (const [i, name] of names.entries()) expected.push([row.path, name, values[i]]);
  }
  const actual = await run();
  if (!Array.isArray(actual) || actual.length !== expected.length) throw Error('Rust declaration probe count differs');
  for (const [i, required] of expected.entries()) {
    if (!isDeepStrictEqual(actual[i], required)) throw Error('declaration mismatch: ' + required[0] + ' ' + required[1]);
  }
  return {modules:rows.length, declarations:expected.length};
}
