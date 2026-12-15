import ts from 'typescript';

export const commandCopySource='apps/desktop/src/command-management.ts';
export const commandCopyTarget='desktop/src/command_management_copy.rs';

export function commandCopy(raw) {
  const file=ts.createSourceFile(commandCopySource,raw.toString(),ts.ScriptTarget.Latest,true);
  function need(condition, label) {
    if (!condition) throw Error('Unsupported Desktop command copy '+label);
    return condition;
  }
  const render=need(file.statements.find(n=>ts.isFunctionDeclaration(n)&&n.name?.text==='presentCommandManagement')?.body,'presentation');
  const owner=need(file.statements.find(n=>ts.isClassDeclaration(n)&&n.name?.text==='DesktopCommandManager'),'owner');
  const runner=need(owner.members.find(n=>ts.isMethodDeclaration(n)&&n.name.getText()==='run')?.body,'run');
  const format=need(file.statements.find(n=>ts.isFunctionDeclaration(n)&&n.name?.text==='format')?.body,'interpolation');
  need(!file.parseDiagnostics.length&&format.getText().includes("text.replace('{path}', path)"),'path formatting');
  const copy = new Set();
  function visit(node) {
    if (ts.isPropertyAccessExpression(node)&&ts.isIdentifier(node.expression)&&node.expression.text==='messages') {
      const name=node.name.text;
      need(/^(?:cliCommand[A-Z][A-Za-z]+|cancel)$/.test(name),'property '+name);
      copy.add(name);
    }
    ts.forEachChild(node,visit);
  }
  visit(render);
  visit(runner);
  need(copy.has('cancel')&&copy.has('cliCommandTitle')&&copy.has('cliCommandChanged'),'required labels');
  return [
    '// Generated from the pinned Desktop command management dialog owner.',
    'use ported_runtime::desktop_locale::DesktopMessages;',
    'pub(super) fn copy(messages: &DesktopMessages, key: &str) -> String {',
    '    match key {',
    ...[...copy].sort().map(name=>`        "${name}" => messages.${name},`),
    '        _ => return key.to_owned(),',
    '    }',
    '    .to_owned()',
    '}',
    '',
  ].join('\n');
}
