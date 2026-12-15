import ts from 'typescript';
import { posix } from 'node:path';

export function pinnedModule(sources, packages, spec, parent) {
  let path;
  if (spec.startsWith('.')) path = posix.join(posix.dirname(parent), spec);
  else {
    const match = /^(@[^/]+\/[^/]+)(?:\/(.*))?$/.exec(spec);
    const pkg = match && packages.get(match[1]);
    if (!pkg) return;
    const key = match[2] ? './' + match[2] : '.';
    const entry = pkg.exports?.[key];
    let decl = typeof entry === 'string' ? entry : entry?.types;
    if (key.startsWith('./src/') && pkg.exports?.['./src/*'] === './src/*') decl = key;
    if (!decl) return;
    path = posix.join(pkg.root, decl.replace(/^\.\/lib\/types\//, './src/').replace(/\.d\.ts$/, '.ts'));
  }
  const target = [path, path.replace(/\.js$/, '.ts'), path + '.ts', path + '/index.ts'].find(p => sources.has(p));
  return target;
}

// Type-check against the pinned package exports, never a second installed
// workspace. Only relative sources and real declaration-to-source entries
// from that package's exports are eligible for native code generation.
export function programFor(sources, packages, roots) {
  const prefix = '/pinned-port/';
  const options = {
    target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.ESNext, moduleResolution: ts.ModuleResolutionKind.Bundler,
    strict: true, skipLibCheck: true, types: [], lib: ['lib.es2022.d.ts', 'lib.dom.d.ts']
  };
  const host = ts.createCompilerHost(options);
  const original = host.getSourceFile.bind(host);
  host.getSourceFile = (name, ...args) => {
    if (!name.startsWith(prefix)) return original(name, ...args);
    const raw = sources.get(name.slice(prefix.length));
    if (raw) return ts.createSourceFile(name, raw.toString('utf8'), options.target, true);
  };
  host.resolveModuleNames = (names, parent) => names.map(spec => {
    const path = pinnedModule(sources, packages, spec, parent.slice(prefix.length));
    if (path) return {resolvedFileName:prefix + path, extension:path.endsWith('.tsx') ? ts.Extension.Tsx : ts.Extension.Ts};
  });
  return ts.createProgram(roots.map(path => prefix + path), options, host);
}

const protocol = '@deepseek-ai/dsh-typert-protocol';
const base = 'packages/typert/protocol/src/types.ts';
const suffix = value => value.replace(/[^a-zA-Z0-9_]/g, '_');
const literal = value => '"' + [...value].map(c => c === '"' || c === '\\' ? '\\' + c :
  c.codePointAt(0) < 32 || c.codePointAt(0) === 127 ? '\\u{' + c.codePointAt(0).toString(16) + '}' : c).join('') + '"';

function mapProperties(tree, path) {
  const result = [];
  function add(node) {
    if (ts.isInterfaceDeclaration(node) && node.name.text === 'RemoteErrorDetailsMap') result.push(...node.members);
  }
  for (const node of tree.statements) {
    if (path === base) add(node);
    if (ts.isModuleDeclaration(node) && ts.isStringLiteral(node.name) && node.name.text === protocol &&
        node.body && ts.isModuleBlock(node.body)) node.body.statements.forEach(add);
  }
  return result;
}

function wireType(checker, type, active = new Set()) {
  const F = ts.TypeFlags;
  if (type.flags & F.String) return 'WireText';
  if (type.flags & F.Number) return 'WireNumber';
  if (type.flags & F.Boolean) return 'bool';
  if (type.flags & F.NonPrimitive) return 'WireObject';
  if (type.isStringLiteral()) return { choices: [type.value] };
  if (type.isUnion() && type.types.every(t => t.isStringLiteral())) return {choices:type.types.map(t => t.value)};
  if (type.isIntersection()) {
    // Only the original unique-symbol brand is erased on the JSON wire.
    const primitive = type.types.find(t => t.flags & (F.String | F.Number));
    const nominal = type.types.filter(t => t !== primitive);
    if (primitive && nominal.length === 1) {
      const props = checker.getPropertiesOfType(nominal[0]);
      const declaration = props.length === 1 && props[0].declarations?.[0];
      if (declaration && declaration.getSourceFile().fileName.endsWith('/packages/util/brand/src/index.ts') &&
          ts.isPropertySignature(declaration) && ts.isComputedPropertyName(declaration.name)) return wireType(checker, primitive);
    }
  }
  if (active.has(type)) throw Error('recursive detail type');
  const next = new Set([...active, type]);
  if (checker.isArrayType(type) || type.target?.symbol?.name === 'ReadonlyArray') {
    const args = checker.getTypeArguments(type);
    if (args.length === 1) return { list: wireType(checker, args[0], next) };
  }
  if (type.flags & F.Object && !checker.getSignaturesOfType(type, ts.SignatureKind.Call).length &&
      !checker.getSignaturesOfType(type, ts.SignatureKind.Construct).length) {
    const indexes = checker.getIndexInfosOfType(type);
    if (indexes.some(i => !(i.type.flags & F.Never))) throw Error('open detail index');
    const fields = [];
    for (const prop of checker.getPropertiesOfType(type)) {
      const decl = prop.valueDeclaration ?? prop.declarations?.[0];
      if (!decl || !ts.isPropertySignature(decl)) throw Error('non-field detail member');
      const optional = !!(prop.flags & ts.SymbolFlags.Optional);
      let child = checker.getTypeOfSymbolAtLocation(prop, decl);
      if (optional && child.isUnion()) {
        const values = child.types.filter(t => !(t.flags & F.Undefined));
        if (values.length === 1) child = values[0];
        else if (values.length && values.every(t => t.isStringLiteral())) {
          fields.push({name:prop.name, optional, type:{choices:values.map(t=>t.value)}}); continue;
        } else if (values.length === 2 && values.every(t => t.flags & F.BooleanLiteral)) {
          fields.push({name:prop.name, optional, type:'bool'}); continue;
        }
      }
      fields.push({name:prop.name, optional, type:wireType(checker, child, next)});
    }
    return { fields };
  }
  throw Error('unresolved detail type: ' + checker.typeToString(type));
}

export function remoteErrors(sources, packages) {
  const roots = [...sources].filter(([path, bytes]) => path.startsWith('packages/') &&
    bytes.includes('interface RemoteErrorDetailsMap') && mapProperties(
      ts.createSourceFile(path, bytes.toString('utf8'), ts.ScriptTarget.Latest, true), path).length).map(([path]) => path);
  const program = programFor(sources, packages, roots);
  const checker = program.getTypeChecker();
  const entries = [];
  for (const path of roots) {
    const tree = program.getSourceFile('/pinned-port/' + path);
    const members = mapProperties(tree, path);
    const usedInterfaces = new Set();
    const start = entries.length;
    for (const prop of members) {
      if (!ts.isPropertySignature(prop) || !ts.isStringLiteral(prop.name) || !prop.type || prop.questionToken) throw Error('Unsupported failure declaration: ' + path);
      const entry = {path, code:prop.name.text};
      try {
        const schema = wireType(checker, checker.getTypeAtLocation(prop.type));
        if (!schema.fields) throw Error('detail must be a record');
        entry.schema = schema;
        if (ts.isTypeReferenceNode(prop.type) && ts.isIdentifier(prop.type.typeName)) {
          const symbol = checker.getSymbolAtLocation(prop.type.typeName);
          const definition = symbol?.declarations?.[0];
          if (definition && ts.isInterfaceDeclaration(definition) && definition.getSourceFile() === tree &&
              definition.modifiers?.some(m => m.kind === ts.SyntaxKind.ExportKeyword)) {
            entry.publicDetail = definition.name.text;
            usedInterfaces.add(definition);
          }
        }
      } catch (error) { entry.pending = error.message; }
      entries.push(entry);
    }
    const whole = tree.statements.every(stmt =>
      ts.isImportDeclaration(stmt) && stmt.importClause?.isTypeOnly ||
      usedInterfaces.has(stmt) ||
      ts.isExportDeclaration(stmt) && !stmt.moduleSpecifier && stmt.exportClause?.elements?.length === 0 ||
      ts.isModuleDeclaration(stmt) && ts.isStringLiteral(stmt.name) && stmt.name.text === protocol &&
      stmt.body && ts.isModuleBlock(stmt.body) && stmt.body.statements.every(i => ts.isInterfaceDeclaration(i) &&
        i.name.text === 'RemoteErrorDetailsMap' && !i.heritageClauses && !i.typeParameters));
    if (whole && entries.slice(start).every(e => e.schema)) entries[start].whole = true;
  }
  return entries;
}

export function renderRemoteErrors(entries) {
  const seen = new Set(), variantNames = new Set(), declarations = [], variants = [], vocabulary=[], readers=[], publicShapes = new Map();
  function render(type, name, topLevel = false) {
    if (typeof type === 'string') return type;
    if (type.list) return 'Vec<' + render(type.list, name + '_item') + '>';
    if (seen.has(name)) throw Error('Duplicate generated failure name: ' + name);
    seen.add(name);
    if (type.choices) {
      declarations.push('#[derive(Debug, serde::Serialize, serde::Deserialize)]\npub enum ' + name + ' {\n' +
        type.choices.map((value, i) => '    #[serde(rename = ' + literal(value) + ')] V' + i + ',').join('\n') + '\n}');
    } else {
      const fieldNames = new Set();
      const fields = type.fields.map(field => {
        const id = 'f_' + suffix(field.name);
        if (fieldNames.has(id)) throw Error('Duplicate generated field: ' + name + '.' + id);
        fieldNames.add(id);
        let fieldType = render(field.type, name + '_' + id);
        const attrs = ['rename = ' + literal(field.name)];
        if (field.optional) {
          fieldType = 'MaybeMissing<' + fieldType + '>';
          attrs.push('default', 'skip_serializing_if = "MaybeMissing::is_missing"');
        }
        return '    #[serde(' + attrs.join(', ') + ')]\n    pub ' + id + ': ' + fieldType + ',';
      });
      declarations.push('#[derive(Debug, serde::Serialize, serde::Deserialize)]\npub struct ' + name + ' {\n' + fields.join('\n') + '\n}');
    }
    return !topLevel && type.fields ? 'WireRecord<' + name + '>' : name;
  }
  for (const {code, schema, publicDetail, path} of entries) {
    const id = suffix(code);
    if (variantNames.has(id)) throw Error('Duplicate generated failure variant: ' + id);
    variantNames.add(id);
    vocabulary.push(literal(code));
    if (!schema) continue;
    let name;
    if (publicDetail) {
      const canonical = path + '#' + publicDetail;
      name = publicShapes.get(canonical);
      if (!name) {
        name = render(schema, 'D_' + publicDetail, true);
        publicShapes.set(canonical, name);
      }
      declarations.push('pub type D_' + id + ' = ' + name + ';');
    } else name = render(schema, 'D_' + id, true);
    readers.push('            ' + literal(code) + ' => Ok(Some(Self::' + id + '(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),');
    variants.push('    #[serde(rename = ' + literal(code) + ')] ' + id + '(' + name + '),');
  }
  return ['#![allow(non_camel_case_types, non_snake_case)]',
    'use crate::wire::{WireText, WireNumber, WireObject, WireRecord, MaybeMissing};',
    ...declarations, '#[derive(Debug, serde::Serialize)]', '#[serde(tag = "code", content = "details")]',
    'pub enum RemoteDetails {', ...variants, '}',
    'impl RemoteDetails {',
    '    pub fn decode(code: &str, raw: &serde_json::value::RawValue) -> serde_json::Result<Option<Self>> {',
    '        match code {', ...readers, '            _ => Ok(None),', '        }', '    }', '}',
    'pub const CODES: &[&str] = &[\n' + vocabulary.join(',\n') + '\n];',''].join('\n');
}
