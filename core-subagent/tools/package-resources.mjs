import ts from 'typescript';
import {sqlPrefix} from './session-sql.mjs';
import {explicitLocaleDictionaries} from './product-json-inputs.mjs';
import { posix } from 'node:path';
import { createHash } from 'node:crypto';

const workspace = /^(?:packages\/[^/]+\/[^/]+|apps\/[^/]+|vendor\/(?:im\/)?[^/]+)\//;
const fixedProfile = 'packages/boot/app-boot/src/profile.ts';
const templates = 'packages/util/official-bundles/src/bundles.ts';
const dataTarget = 'runtime/resources/package-data.bin';
const indexTarget = 'runtime/resources/package-index.json';

function relativeFile(dir, path) {
  if (typeof path !== 'string' || path.includes('\\') || posix.isAbsolute(path) || /^[a-zA-Z]+:/.test(path)) return undefined;
  const file = posix.join(dir, path);
  return file.startsWith(dir + '/') ? file : undefined;
}
export function resourceInput(row) {
  const base = workspace.exec(row.path)?.[0];
  if (!base || !['runtime','ui','shell','dependency'].includes(row.track)) return false;
  const rel = row.path.slice(base.length);
  return (row.path.startsWith(sqlPrefix) && row.path.endsWith('.sql')) || rel === 'package.json' || /^locale\/.+\.json$|\.(?:ya?ml|svg|png|jpe?g|webp)$/i.test(rel)
    || row.path === fixedProfile || row.path === templates;
}
function variable(source, path, name) {
  const tree = ts.createSourceFile(path, source, ts.ScriptTarget.Latest, true);
  for (const item of tree.statements.filter(ts.isVariableStatement)) {
    const declaration = item.declarationList.declarations.find(d => d.name.getText(tree) === name);
    if (declaration?.initializer) return declaration.initializer;
  }
  throw Error('missing declaration ' + path + ' ' + name);
}
function textLiteral(node) {
  if (!ts.isStringLiteralLike(node)) throw Error('expected a literal string');
  return node.text;
}
function property(node, key) {
  if (!ts.isObjectLiteralExpression(node)) throw Error('expected object for ' + key);
  const prop = node.properties.find(p => ts.isPropertyAssignment(p) && p.name.text === key);
  if (!prop) throw Error('missing property ' + key);
  return prop.initializer;
}
function strings(node) {
  if (!ts.isArrayLiteralExpression(node)) throw Error('expected an array of strings');
  return node.elements.map(textLiteral);
}
function literalRecord(node, project) {
  if (!ts.isObjectLiteralExpression(node)) throw Error('expected literal bundle record');
  const out = Object.create(null);
  for (const entry of node.properties) {
    if (!ts.isPropertyAssignment(entry) || !(ts.isIdentifier(entry.name) || ts.isStringLiteral(entry.name))) throw Error('unexpected bundle record key');
    if (Object.hasOwn(out,entry.name.text)) throw Error('duplicate bundle record key');
    out[entry.name.text] = project(entry.initializer);
  }
  return out;
}

export function officialBundles(source) {
  const tree = ts.createSourceFile(templates,source,ts.ScriptTarget.Latest,true);
  const bindings = {
    PROFILE_TEMPLATES: n => literalRecord(n, v => {
      if (!ts.isObjectLiteralExpression(v) || v.properties.length !== 1) throw Error('unsupported profile template shape');
      return {bundles:strings(property(v,'bundles'))};
    }),
    INSTALLATION_OWNED_PROFILE_TUPLES: n => literalRecord(n,strings),
    RETIRED_BUNDLES: n => {
      if (!ts.isNewExpression(n) || n.expression.getText(tree) !== 'Set' || n.arguments?.length !== 1) throw Error('unsupported retired bundle declaration');
      return [...new Set(strings(n.arguments[0]))];
    },
    DEFAULT_PROFILE_BUNDLES: strings, OPTIONAL_BUNDLES: strings, ON_DEMAND_BUNDLES: strings, CONNECTOR_BUNDLES: strings,
  };
  const out = Object.create(null);
  let hasTemplate = false;
  for (const item of tree.statements) {
    if (ts.isInterfaceDeclaration(item) && item.name.text === 'ProfileTemplate' && item.members.length === 1) {
      const field = item.members[0];
      if (ts.isPropertySignature(field) && field.name.getText(tree) === 'bundles' && !field.questionToken &&
          ts.isTypeOperatorNode(field.type) && field.type.operator === ts.SyntaxKind.ReadonlyKeyword &&
          ts.isArrayTypeNode(field.type.type) && field.type.type.elementType.kind === ts.SyntaxKind.StringKeyword) {
        hasTemplate = true; continue;
      }
    }
    if (!ts.isVariableStatement(item) || !(item.declarationList.flags & ts.NodeFlags.Const) ||
        !item.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword)) throw Error('unsupported official bundle module statement');
    for (const decl of item.declarationList.declarations) {
      const name = decl.name.getText(tree);
      if (!Object.hasOwn(bindings,name) || Object.hasOwn(out,name)) throw Error('unexpected official bundle declaration ' + name);
      out[name] = bindings[name](decl.initializer);
    }
  }
  if (!hasTemplate || Object.keys(out).length !== Object.keys(bindings).length || !out.PROFILE_TEMPLATES.web) throw Error('incomplete official bundle API');
  return out;
}
export function packageResources(inputs, output, sqlPaths=[]) {
  const all = new Map([...inputs].map(([path, {raw}]) => [path, raw]));
  const catalog = { packages: Object.create(null), locales: Object.create(null), icons: Object.create(null), files: Object.create(null) };
  const templatesSource = all.get(templates).toString();
  const profileSource = all.get(fixedProfile).toString();
  catalog.profile = {
    official: officialBundles(templatesSource),
    patch: textLiteral(variable(profileSource, fixedProfile, 'PROFILE_PATCH_TEMPLATE')),
    workspace: textLiteral(variable(profileSource, fixedProfile, 'PROFILE_PNPM_WORKSPACE')),
  };
  const selected = new Map();
  function keep(path, kind) {
    if (!path || !inputs.has(path)) throw Error('missing pinned package resource ' + path);
    selected.set(path, kind);
    return path;
  }
  for (const path of sqlPaths) keep(path,'session-sql');
  const languages = /^[A-Za-z]{2,8}(?:-[A-Za-z0-9]{1,8})*$/;
  for (const [path, {raw}] of inputs) {
    const dir = workspace.exec(path)[0].slice(0,-1);
    if (path !== dir + '/package.json') continue;
    const pkg = JSON.parse(raw);
    if (!pkg.name || catalog.packages[pkg.name]) throw Error('invalid workspace package ' + path);
    const exports = pkg.exports ?? {};
    const descriptor = { dir, manifest: keep(path, 'manifest'), exportedManifest: exports['./package.json'] === './package.json', patches: [] };
    if (pkg.dsh?.bundle) {
      const patches = pkg.dsh.bundle.patch;
      if (typeof patches !== 'string' && !(Array.isArray(patches) && patches.every(p => typeof p === 'string'))) throw Error('unexpected bundle patch ' + path);
      descriptor.patches = [patches].flat().map(p => keep(relativeFile(dir, p), 'patch'));
    }
    catalog.packages[pkg.name] = descriptor;
    for (const [key, target] of Object.entries(exports)) {
      if (typeof target !== 'string') continue;
      const specifier = pkg.name + key.slice(1).replace(/\/(?:locale\/\*\.json|icon)$/, '');
      if (/(?:^|\/)locale\/\*\.json$/.test(key)) {
        if (!target.endsWith('/*.json') || target.slice(0, -7).includes('*')) throw Error('unsupported locale export ' + path);
        const prefix = relativeFile(dir, target.slice(0,-7)) + '/';
        const locales = Object.create(null);
        for (const file of inputs.keys()) {
          if (!file.startsWith(prefix)) continue;
          const match = /^([^/]+)\.json$/.exec(file.slice(prefix.length));
          if (!match) continue;
          const language = match[1].toLowerCase();
          if (!languages.test(match[1]) || locales[language]) throw Error('duplicate or invalid locale ' + file);
          JSON.parse(all.get(file));
          locales[language] = keep(file, 'locale');
        }
        if (!locales.en) throw Error('missing English plugin locale ' + path);
        catalog.locales[specifier] = locales;
      } else if (key.endsWith('/icon')) {
        catalog.icons[specifier] = keep(relativeFile(dir, target), 'icon');
      }
    }
    for (const {specifier,entries} of explicitLocaleDictionaries(dir,pkg,all)) {
      catalog.locales[specifier] = Object.fromEntries(entries.map(({language,path})=>[language,keep(path,'locale')]));
    }
    if (descriptor.exportedManifest && typeof pkg.icon === 'string') {
      catalog.icons[pkg.name] = keep(relativeFile(dir, pkg.icon), 'icon');
    }
  }
  const desktopHost = JSON.parse(all.get('apps/desktop-host/package.json'));
  const installed = new Set([desktopHost.name]);
  for (const name of installed) {
    const item = catalog.packages[name];
    item.installed = true;
    const manifest = JSON.parse(all.get(item.manifest));
    for (const dependency of Object.keys({...manifest.dependencies,...manifest.optionalDependencies})) {
      if (catalog.packages[dependency]) installed.add(dependency);
    }
  }
  for (const item of Object.values(catalog.packages)) item.installed ??= false;
  const chunks = [], entries = [];
  let offset = 0;
  for (const [path, kind] of [...selected].sort(([a],[b]) => a < b ? -1 : a > b ? 1 : 0)) {
    const {raw, row} = inputs.get(path);
    catalog.files[path] = [offset, raw.length];
    const hash = createHash('sha1').update('blob ' + raw.length + '\0').update(raw).digest('hex');
    if (hash !== row.blob) throw Error('resource bytes differ ' + path);
    entries.push({path, gitBlob: row.blob, kind, offset, size: raw.length});
    chunks.push(raw);
    offset += raw.length;
    row.ruleIds.push('package-resource');
    row.targets = [...new Set([...(row.targets ?? []), dataTarget, indexTarget])];
    // Node entrypoints in manifests and evaluation of YAML rows have separate ports.
    if (kind === 'session-sql') row.ruleIds.push('sqlite-session');
    if (['locale','icon','session-sql'].includes(kind) && row.status === 'review') row.status = 'retained-in-product';
  }
  output.set(dataTarget, Buffer.concat(chunks));
  output.set(indexTarget, JSON.stringify(catalog) + '\n');
  return {data: dataTarget, index: indexTarget, entries};
}
