import ts from 'typescript';
import {rustString} from './contracts.mjs';

export const profileConditionSources = [
  'vendor/loader/src/config/entry.ts', 'vendor/loader/src/config/utils.ts',
  'apps/cli/src/profile-boot.ts', 'apps/desktop-host/src/index.ts',
];
export const profileConditionTarget = 'runtime/src/profile_condition_contract.rs';

function find(root, predicate) {
  const results = [];
  function visit(node) {
    if (predicate(node)) results.push(node);
    ts.forEachChild(node, visit);
  }
  visit(root);
  if (results.length !== 1) throw Error('Unexpected profile condition AST matches: '+results.length);
  return results[0];
}
function shape(node, expected) {
  function tokens(source) {
    const t = ts.createScanner(ts.ScriptTarget.Latest, true, ts.LanguageVariant.Standard, source);
    const result = [];
    while (t.scan() !== ts.SyntaxKind.EndOfFileToken) result.push(t.getTokenText());
    return JSON.stringify(result);
  }
  if (!node || tokens(node.getText()) !== tokens(expected)) throw Error('Unmapped profile condition: '+expected);
}
export function profileConditionContract(sources) {
  const [entry, utils, cli, desktop] = profileConditionSources.map(path => {
    const file = ts.createSourceFile(path, sources.get(path).toString(), ts.ScriptTarget.Latest,true);
    if (file.parseDiagnostics.length) throw Error('Invalid profile condition source: '+path);
    return file;
  });
  const getter = find(entry, n => ts.isGetAccessorDeclaration(n) && n.name.getText() === 'disabled');
  shape(getter.body, `{
    if (this.options.group) return false
    let entry: Entry | undefined = this
    do { if (this._resolveDisabled(entry.options)) return true
         entry = entry.parent.ctx.fiber.entry } while (entry)
    return false
  }`);
  const method = find(entry, n => ts.isMethodDeclaration(n) && n.name.getText() === '_resolveDisabled');
  shape(method.body, '{return isJsExpr(options.disabled) ? Boolean(this.evaluate(options.disabled.__jsExpr)) : Boolean(options.disabled)}');
  shape(find(entry,n=>ts.isMethodDeclaration(n) && n.name.getText()==='evaluate').body,
    '{return evaluate(this.ctx, expr)}');
  shape(find(utils,n=>ts.isFunctionDeclaration(n) && n.name?.text === 'isJsExpr').body,
    "{return value instanceof Object && typeof value.__jsExpr === 'string'}");
  const service = find(cli,n=>ts.isCallExpression(n) && n.expression.getText()==='hostCtx.provide' &&
    n.arguments[1]?.getText()==='profileContext');
  if (!ts.isStringLiteral(service.arguments[0])) throw Error('Dynamic launch profile service');
  const options = find(cli,n=>ts.isVariableDeclaration(n) && n.name.getText()==='profileContext').initializer;
  shape(options.properties.find(p=>p.name?.getText()==='name'), 'name: options.profile');
  const run = find(desktop,n=>ts.isCallExpression(n) && n.expression.getText()==='runProfile');
  const profile = run.arguments[0].properties.find(p=>p.name?.getText()==='profile')?.initializer;
  if (!profile || !ts.isStringLiteral(profile)) throw Error('Dynamic Desktop launch profile');
  return '// Generated from Loader Entry.disabled and the Desktop profile provider.\n' +
    'pub(super) const PROFILE_SERVICE: &str = '+rustString(service.arguments[0].text)+';\n' +
    'pub(super) const PROFILE_NAME: &str = '+rustString(profile.text)+';\n' +
    `pub(super) fn disabled(frame: &Frame<'_>) -> Option<bool> {
    if frame.row.is_some_and(|row| truthy(row.get("group"))) {
        return Some(false);
    }
    let mut current = Some(frame);
    while let Some(entry) = current {
        if let Some(row) = entry.row {
            if frame.flag(row.get("disabled"))? {
                return Some(true);
            }
        }
        current = entry.parent;
    }
    Some(false)
}
`;
}
