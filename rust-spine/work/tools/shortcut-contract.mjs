import ts from 'typescript';
import {scalarRegex,rustPattern} from './scalar-regex.mjs';
import vm from 'node:vm';

const root = 'packages/client/shortcuts/src/';
const reasons = [null, 'reserved', 'unsupported-browser', 'modifier-required', 'unsupported-key'];
const profiles = ['desktop:windows', 'desktop:macos', 'desktop:linux', 'web:windows', 'web:macos', 'web:linux'];

function tree(sources, path) {
  const file = ts.createSourceFile(path, sources.get(path).toString(), ts.ScriptTarget.Latest, true);
  if (file.parseDiagnostics.length) throw Error('Invalid shortcut source: ' + path);
  return file;
}

// Execute only the pinned pure declarations in a context without Node or module imports.
// Limit the generated alphabet to the two code families, F1–F24 and the named key table.
export function shortcutContract(sources) {
  const binding = tree(sources, root + 'binding.ts');
  const config = tree(sources, root + 'configuration.ts');
  const adapter = tree(sources, 'apps/desktop/src/keybindings.ts');
  const normalize = binding.statements.find(x => x.name?.text === 'normalizeBinding');
  if (!normalize?.getText(binding).includes('/^(Key[A-Z]|Digit[0-9]|F([1-9]|1[0-9]|2[0-4]))$/u.test(code)')) {
    throw Error('Unsupported physical shortcut code family');
  }
  const declarations = binding.statements.filter(x => ts.isVariableStatement(x) || ts.isFunctionDeclaration(x));
  const issue = config.statements.find(x => x.name?.text === 'bindingIssue');
  if (!issue || !ts.isFunctionDeclaration(issue)) throw Error('Missing binding issue function');
  const body = [...declarations.map(n => n.getText(binding)), issue.getText(config)].join('\n').replace(/^export function /gm, 'function ');
  const js = ts.transpileModule(body, {compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
  const context = vm.createContext(Object.create(null), {codeGeneration:{strings:false,wasm:false}});
  const policy = vm.runInContext(js + '\n;({keyNames,modifierOrder,bindingIssue,normalizeBinding})', context, {timeout:1500});
  const range = (n, fn) => Array.from({length:n}, (_,i) => fn(i));
  const keys = [...Object.keys(policy.keyNames), ...range(26,i => 'Key'+String.fromCharCode(65+i)),
    ...range(10,i => 'Digit'+i), ...range(24,i => 'F'+(i+1))].sort();
  if (new Set(keys).size !== keys.length || keys.some(k=> !/^[A-Za-z][A-Za-z0-9]*$/.test(k))
    || Array.from(policy.modifierOrder).join() !== 'control,alt,shift,meta') throw Error('Unexpected physical key table');
  const pattern = config.statements.filter(ts.isVariableStatement).flatMap(s=>[...s.declarationList.declarations])
    .find(d=>d.name.getText(config)==='commandPattern')?.initializer;
  if (pattern?.kind !== ts.SyntaxKind.RegularExpressionLiteral ||
    pattern.getText(config) !== '/^[a-z][a-zA-Z0-9-]*(?:\\.[a-zA-Z][a-zA-Z0-9-]*)+$/u')
    throw Error('Unsupported command identifier grammar');
  const masks = range(16, mask => policy.modifierOrder.filter((_,i) => mask & (1 << i)));
  for (const platform of ['windows','macos','linux']) {
    const primary = platform === 'macos' ? 'meta' : 'control';
    for (const modifiers of masks) {
      const input = [...modifiers].reverse().map(m => m === primary ? 'primary' : m);
      const normalized = policy.normalizeBinding({code:'KeyB',secondCode:'KeyA',modifiers:[...input,...input]},platform);
      if (normalized.code !== 'KeyA' || normalized.secondCode !== 'KeyB' ||
        normalized.modifiers.join() !== modifiers.join()) throw Error('Unsupported shortcut normalization');
    }
  }
  for (const code of keys) {
    if (policy.normalizeBinding({code,modifiers:[]},'windows').code !== code) throw Error('Unsupported single shortcut');
  }
  const rows = [], rowIds = new Map();
  function rowId(values) {
    const key = values.join(',');
    if (!rowIds.has(key)) { rowIds.set(key, rows.length); rows.push(values); }
    return rowIds.get(key);
  }
  function classify(binding, runtime, platform) {
    const which = reasons.indexOf(policy.bindingIssue(binding, runtime, platform));
    if (which < 0) throw Error('Unknown binding issue');
    return which;
  }
  const tables = profiles.map(profile => {
    const [runtime, platform] = profile.split(':');
    return keys.map((code,i) => {
      const singles = masks.map(modifiers => classify({code,modifiers}, runtime, platform));
      const pairs = masks.map(modifiers => {
        let value;
        for (const secondCode of keys.slice(i+1)) {
          const next = classify({code,secondCode,modifiers}, runtime, platform);
          if (value !== undefined && value !== next) throw Error('Second key needs an independent policy row');
          value = next;
        }
        return value ?? 0; // Last code cannot start a sorted pair.
      });
      return [rowId(singles),rowId(pairs)];
    });
  });
  if (rows.length > 256) throw Error('Shortcut issue table too large');
  const desktop = adapter.statements.find(x=>x.name?.text === 'desktopKeybindings');
  const path = desktop?.body?.statements[0]?.declarationList?.declarations[0]?.initializer;
  if (!path || !ts.isCallExpression(path) || path.expression.getText(adapter) !== 'join' ||
    path.arguments.length !== 2 || path.arguments[0].getText(adapter) !== 'userData' ||
    !ts.isStringLiteral(path.arguments[1]) || !/^[a-zA-Z0-9_-]+\.json$/.test(path.arguments[1].text))
    throw Error('Unsupported shortcut preference path');
  if (!desktop.getText(adapter).includes("writeFileAtomic(path, raw, { mode: 0o600, dirMode: 0o700 })"))
    throw Error('Unexpected shortcut write policy');
  const strings = items => items.map(s=>JSON.stringify(s)).join(', ');
  return [
    '// Generated from the pinned shortcut protocol and desktop storage adapter.',
    'pub const FILE: &str = '+JSON.stringify(path.arguments[1].text)+';',
    'pub(super) static COMMAND: std::sync::LazyLock<crate::scalar_pattern::Pattern> = std::sync::LazyLock::new(|| '+rustPattern(scalarRegex(pattern.getText(config)))+');',
    'pub const PROFILES: &[&str] = &['+strings(profiles)+'];',
    'pub const MODIFIERS: &[&str] = &['+strings(policy.modifierOrder)+'];',
    'pub const KEYS: &[&str] = &['+strings(keys)+'];',
    'pub const REASONS: &[&str] = &['+strings(['',...reasons.slice(1)])+'];',
    'pub const ROWS: &[[u8; 16]] = &[\n'+rows.map(r=>'    '+JSON.stringify(r)+',').join('\n')+'\n];',
    'pub const TABLES: &[[[u8; 2]; '+keys.length+']] = &[\n'+tables.map(t=>'    '+JSON.stringify(t)+',').join('\n')+'\n];',
    ''
  ].join('\n');
}


export function shortcutIpc(sources) {
  const ipc = tree(sources, 'apps/desktop/src/ipc.ts');
  const decl = ipc.statements.filter(ts.isVariableStatement).flatMap(s=>[...s.declarationList.declarations])
    .find(d=>d.name.getText(ipc)==='DESKTOP_IPC');
  const init = decl?.initializer;
  const value = init && ts.isAsExpression(init) ? init.expression : init;
  if (!value || !ts.isObjectLiteralExpression(value)) throw Error('Unsupported shortcut IPC registry');
  const channels = {};
  for (const key of ['shortcutsGet','shortcutsEdit','shortcutsInput','shortcutsCloseWindow','shortcutsChanged','shortcutsRecording']) {
    const prop=value.properties.find(p=>p.name?.getText(ipc)===key);
    if (!prop || !ts.isPropertyAssignment(prop) || !ts.isStringLiteral(prop.initializer) ||
      !/^[a-zA-Z0-9:_.-]+$/.test(prop.initializer.text)) throw Error('Missing shortcut IPC channel: '+key);
    channels[key]=prop.initializer.text;
  }
  if (new Set(Object.values(channels)).size !== Object.keys(channels).length) throw Error('Duplicate shortcut channels');
  return {js:'export const channels = Object.freeze('+JSON.stringify(channels,null,2)+');\n',
    rust:'// Generated from the pinned desktop IPC declarations.\npub const CHANGED: &str = '+JSON.stringify(channels.shortcutsChanged)+';\n'};
}
