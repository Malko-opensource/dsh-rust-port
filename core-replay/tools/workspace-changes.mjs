import ts from 'typescript';

const base = 'packages/api/workspace-files/';
export const workspaceChangesSources = ['src/changes.ts', 'src/descent.ts', 'tests/descent.spec.ts'].map(p => base + p);
export const workspaceChangesTarget = 'runtime/src/workspace_files/changes_contract.rs';

function requireShape(ok, label) {
  if (!ok) throw Error('Unrecognized workspace changes contract: ' + label);
}
function nodes(root, match) {
  const found = [];
  function visit(node) {
    if (match(node)) found.push(node);
    ts.forEachChild(node, visit);
  }
  visit(root);
  return found;
}
function rust(text) {
  requireShape(typeof text === 'string' && !/[\u0000-\u001f]/u.test(text), 'printable string');
  return JSON.stringify(text);
}
function tree(sources, path) {
  const input = sources.get(path);
  requireShape(input !== undefined, path);
  const parsed = ts.createSourceFile(path, input.toString(), ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
  requireShape(!parsed.parseDiagnostics.length, path);
  return parsed;
}
function descentRule(source) {
  const fn = source.statements.find(s => ts.isFunctionDeclaration(s) && s.name.text === 'workspaceDescent');
  const statements = fn?.body.statements;
  requireShape(statements?.length === 7, 'descent steps');
  const init = i => statements[i].declarationList?.declarations[0]?.initializer;
  const rootSlash = init(0)?.arguments?.[0]?.text;
  const separator = init(2);
  requireShape(init(0)?.expression?.getText() === 'root.startsWith' && rootSlash === '/' &&
    statements[1].expression.getText() === '!posix && !win32.isAbsolute(root)' &&
    separator.condition.text === 'posix' && separator.whenTrue.text === rootSlash && separator.whenFalse.text === '\\', 'root/separator');
  requireShape(init(3).getText() === String.raw`root.replace(posix ? /\/+$/u : /\\+$/u, '')` &&
    statements[4].expression.getText() === 'directory !== base && !directory.startsWith(`${base}${separator}`)' &&
    init(5).getText() === String.raw`directory.slice(base.length).split(posix ? '/' : /[\\/]/u).filter(name => name !== '' && name !== '.')`, 'ancestor spelling');
  const ret = statements[6].expression;
  requireShape(ret.condition.expression.getText() === 'names.includes' && ret.whenTrue.getText() === 'undefined' &&
    ret.whenFalse.expression.getText() === 'names.join', 'descent result');
  const reject = ret.condition.arguments[0].text, join = ret.whenFalse.arguments[0].text;
  requireShape(reject === '..' && join === '/', 'child separator and parent traversal');
  return `#[rustfmt::skip]
pub(super) fn descent(root: &[u16], directory: &[u16]) -> Option<Vec<u16>> {
    let posix = root.first() == Some(&47);
    let slash = |unit: u16| unit == 47 || unit == 92;
    let drive = root.len() >= 3
        && root[0] <= 127
        && (root[0] as u8).is_ascii_alphabetic()
        && root[1] == 58
        && slash(root[2]);
    if !posix && !root.first().is_some_and(|&u| slash(u)) && !drive {
        return None;
    }
    let separator = if posix { 47 } else { 92 };
    let end = root.iter().rposition(|&c| c != separator).map_or(0, |i| i + 1);
    let suffix = directory.strip_prefix(&root[..end])?;
    if !suffix.is_empty() && suffix[0] != separator {
        return None;
    }
    let mut path = Vec::new();
    for name in suffix.split(|&c| c == 47 || !posix && c == 92) {
        if name.is_empty() || name == [46] { continue; }
        if name == [46, 46] { return None; }
        if !path.is_empty() { path.push(47); }
        path.extend_from_slice(name);
    }
    Some(path)
}`;
}
function frameRules(source) {
  const cls = source.statements.find(s => ts.isClassDeclaration(s) && s.name.text === 'WorkspaceChangeFeed');
  const follow = cls?.members.find(s => s.name?.text === 'follow');
  requireShape(follow, 'follow');
  const on = nodes(cls, n => ts.isCallExpression(n) && n.expression.getText() === 'ctx.on');
  const failures = nodes(follow, n => ts.isNewExpression(n) && n.expression.getText() === 'RemoteError');
  requireShape(on.length === 1 && failures.length === 2 && failures[0].arguments[0].text === 'workspace-file/outside-workspace' &&
    failures[1].arguments[0].text === 'workspace-file/watch-unsupported', 'observation and error sites');
  const guard = nodes(follow, n => ts.isIfStatement(n) && n.expression.getText().includes('workspaceDescent('));
  requireShape(guard.length === 1 && guard[0].expression.getText() ===
    "info?.type === 'directory' && !this.ctx.fs.contains(root, target) && workspaceDescent(root.displayPath, target.displayPath) === undefined",
    'directory authority');
  const yields = nodes(follow, ts.isYieldExpression);
  requireShape(yields.length === 2, 'ready and change yields');
  const props = node => Object.fromEntries(node.properties.map(p => [p.name.text,p.initializer ?? p.name]));
  const ready = props(yields[0].expression), changed = props(yields[1].expression);
  const conditional = changed.change;
  requireShape(ready.kind.text === 'ready' && changed.kind.text === 'change' &&
    conditional.condition.getText() === 'info !== undefined' && props(conditional.whenTrue).version.getText() === 'info.version' &&
    props(conditional.whenFalse).absent.getText() === 'true' &&
    [conditional.whenTrue,conditional.whenFalse].every(p => props(p).absolutePath.getText() === 'absolutePath'), 'frame metadata');
  const sourceOf = s => s.expression.getText();
  const awaited = nodes(follow, ts.isAwaitExpression).map(sourceOf);
  requireShape(awaited.some(text => text.startsWith('this.ctx.fs.watch(target,')) && awaited.includes('stat()') &&
    follow.body.getText().includes('observed.targetKey !== target.targetKey') &&
    follow.body.getText().includes('await follower.close()'), 'ready, identity filter, cleanup');
  return `use crate::wire::WireText;
use serde::Serialize;

pub(super) const OBSERVED: &str = ${rust(on[0].arguments[0].text)};
pub(super) const OUTSIDE: &str = ${rust(failures[0].arguments[1].text)};

#[derive(Debug, Serialize)]
#[serde(tag = "kind")]
pub enum WatchFrame {
    #[serde(rename = ${rust(ready.kind.text)})]
    Ready,
    #[serde(rename = ${rust(changed.kind.text)})]
    Change { change: Change },
}

#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum Change {
    Present {
        #[serde(rename = "absolutePath")]
        absolute_path: WireText,
        version: WireText,
    },
    Absent {
        #[serde(rename = "absolutePath")]
        absolute_path: WireText,
        absent: bool,
    },
}`;
}
function cases(source) {
  const checks = nodes(source, n => ts.isCallExpression(n) && n.expression.getText() === 'workspaceDescent').map(call => {
    const assertion = call.parent.parent.parent;
    requireShape(call.parent.expression.text === 'expect' && call.arguments.length === 2 && call.arguments.every(ts.isStringLiteral) &&
      ts.isCallExpression(assertion) && ['toBe','toBeUndefined'].includes(assertion.expression.name.text), 'source test');
    const result = assertion.expression.name.text === 'toBe' ? 'Some(' + rust(assertion.arguments[0].text) + ')' : 'None';
    return '        (' + call.arguments.map(a => rust(a.text)).join(', ') + ', ' + result + '),';
  });
  requireShape(checks.length > 0, 'descent fixtures');
  return ['#[test]', '#[rustfmt::skip]', 'fn pinned_workspace_descent_examples() {', '    for (root, directory, expected) in [', ...checks,
    '    ] {', '        let units = |s: &str| s.encode_utf16().collect::<Vec<_>>();',
    '        assert_eq!(descent(&units(root), &units(directory)), expected.map(units), "{root}, {directory}");', '    }', '}'].join('\n');
}

export function workspaceChangesContract(sources) {
  const [changes, descent, tests] = workspaceChangesSources.map(p => tree(sources,p));
  return '// Generated from workspace changes, path descent and the original descent examples.\n' +
    [frameRules(changes), descentRule(descent), cases(tests)].join('\n\n') + '\n';
}
