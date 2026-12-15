import ts from 'typescript';
import {createHash} from 'node:crypto';
import {clientValueSource} from './client-values.mjs';
import {wireModuleId} from './wire-catalog.mjs';

export const terminalOutputPath = 'packages/terminal/terminal-bash/src/sanitize.ts';

export function terminalOutputContract(source) {
  const tree=ts.createSourceFile(terminalOutputPath,source,ts.ScriptTarget.Latest,true);
  const owner=tree.statements.find(n=>ts.isClassDeclaration(n) && n.name?.text==='TerminalSanitizer');
  if (!owner || tree.parseDiagnostics.length) throw Error('Missing terminal output state machine');
  // Review the state machine when executable control flow changes. Comments and TS types erase.
  const hash=createHash('sha256').update(clientValueSource(owner.getText(tree))).digest('hex');
  if (hash!=='70f7c73a35d192fff732ef4ae599481d6ec58a9af2f6aff9c6b4e7ade3988232')
    throw Error('Unreviewed terminal output state machine '+hash);
  const controls=new Map(), kinds=[], limits=new Map();
  function inspect(node) {
    if (ts.isVariableDeclaration(node) && ts.isIdentifier(node.name) && node.initializer &&
        ts.isCallExpression(node.initializer) && node.initializer.expression.getText(tree)==='this.pending.indexOf')
      controls.set(node.name.text,node.initializer.arguments[0].text);
    if (ts.isBinaryExpression(node)) {
      if (node.left.getText(tree)==='kind' && ts.isStringLiteral(node.right)) kinds.push(node.right.text);
      if (node.left.getText(tree)==='code' && ts.isNumericLiteral(node.right))
        limits.set(node.operatorToken.getText(tree),Number(node.right.text));
    }
    if (ts.isCallExpression(node) && node.expression.getText(tree)==='complete.endsWith')
      controls.set('cr',node.arguments[0].text);
    ts.forEachChild(node,inspect);
  }
  inspect(owner);
  const st=controls.get('stringTerminator');
  if (st?.length!==2 || st[0]!==controls.get('escape') || kinds.length!==2 || limits.size!==2)
    throw Error('Incomplete terminal control alphabet');
  const alphabet={ESC:st[0],BEL:controls.get('bel'),OSC:kinds[0],CSI:kinds[1],SLASH:st[1],CR:controls.get('cr')};
  const id=wireModuleId(terminalOutputPath);
  return [
    'pub use crate::scalar_functions::'+id+'::{f_normalizeTerminalText as normalize_terminal_text, C_CONTROLLED_PROMPT as CONTROLLED_PROMPT, C_PROMPT_MARKER_PREFIX as PROMPT_MARKER_PREFIX};',
    'pub use crate::wire_records::'+id+'::T_SanitizedChunk as SanitizedChunk;',
    ...Object.entries(alphabet).map(([name,char])=>{
      if (char?.length!==1) throw Error('Invalid terminal control '+name);
      return 'const '+name+': u16 = '+char.charCodeAt(0)+';';
    }),
    'fn final_csi(unit: u16) -> bool { ('+limits.get('>=')+'..='+limits.get('<=')+').contains(&unit) }',
    '',
  ].join('\n');
}
