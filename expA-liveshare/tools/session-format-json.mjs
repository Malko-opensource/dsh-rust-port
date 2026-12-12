import ts from 'typescript';
import {createHash} from 'node:crypto';
import {clientValueSource} from './client-values.mjs';
import {wireModuleId} from './wire-catalog.mjs';
import {rustString} from './contracts.mjs';

export const sessionJsonPath='packages/session/session-format/src/json.ts';
const errorPath='packages/session/session-format/src/error.ts';

export function sessionJsonContract(text) {
  const tree=ts.createSourceFile(sessionJsonPath,text,ts.ScriptTarget.Latest,true);
  const funcs=new Map(tree.statements.filter(ts.isFunctionDeclaration).map(node=>[node.name.text,node]));
  const js=clientValueSource(text);
  const hash=createHash('sha256').update(js).digest('hex');
  if (tree.parseDiagnostics.length || hash!=='73b5ee27b3e7b90b951bfae7134d231c731e1086fa39f6777b5adf4a2a7a55ad') throw Error('Unreviewed session JSON validation '+hash);
  const count=funcs.get('sessionFormatCount'), integer=funcs.get('sessionFormatSafeInteger');
  const version=funcs.get('sessionFormatVersion'), inspect=funcs.get('inspectSessionFormatVersion');
  const json=funcs.get('snapshotSessionFormatJson'), header=funcs.get('snapshotSessionFormatHeader');
  const error=stmt=>stmt.expression.arguments[0];
  function suffix(template) {
    if (!ts.isTemplateExpression(template) || template.head.text || template.templateSpans.length!==1 ||
        template.templateSpans[0].expression.getText(tree)!=='label') throw Error('Unexpected Session format error template');
    return rustString(template.templateSpans[0].literal.text);
  }
  const thrown=stmt=>error(ts.isBlock(stmt.thenStatement)?stmt.thenStatement.statements[0]:stmt.thenStatement);
  const result=['// Generated from the durable Session JSON boundary.',
    'use crate::error_classes::'+wireModuleId(errorPath)+'::SessionFormatError;',
    'const VERSION_LABEL: &str = '+rustString(version.parameters[1].initializer.text)+';',
    'const HEADER_LABEL: &str = '+rustString(header.parameters[1].initializer.text)+';',
    'const VALUE_LABEL: &str = '+rustString(json.parameters[1].initializer.text)+';',
    'const OBJECT_ERROR: &str = '+rustString(thrown(inspect.body.statements[0]).text)+';',
    'const SNAPSHOT_ERROR: &str = '+suffix(thrown(json.body.statements[1]))+';',
    'const HEADER_OBJECT_ERROR: &str = '+suffix(thrown(header.body.statements[1]))+';',
    'const VERSION_FIELD: &str = '+rustString(inspect.body.statements[1].expression.arguments[0].argumentExpression.text)+';',
  ];
  function invalid(node) {
    if(ts.isBinaryExpression(node) && node.operatorToken.kind===ts.SyntaxKind.BarBarToken)
      return invalid(node.left)+' || '+invalid(node.right);
    const code=node.getText(tree);
    if (code==='!Number.isSafeInteger(value)') return 'value.fract() != 0.0 || value.abs() > 9_007_199_254_740_991.0';
    if (code==='(value as number) < 0') return 'value < 0.0';
    if (code==='Object.is(value, -0)') return 'value.to_bits() == (-0.0f64).to_bits()';
    throw Error('Unsupported session integer predicate '+code);
  }
  for(const [role,owner] of [['count',count],['integer',integer]]) {
    const guard=owner.body.statements[0];
    result.push('pub(crate) fn valid_'+role+'(value: f64) -> bool { !('+invalid(guard.expression)+') }',
      'const '+role.toUpperCase()+'_ERROR: &str = '+suffix(thrown(guard))+';');
  }
  result.push('fn check_header_fields(root: JsonRef<\'_>, label: &[u16]) -> Result<(), NativeError> {');
  for(const stmt of header.body.statements.slice(2,-1)) {
    if(ts.isExpressionStatement(stmt)) {
      const call=stmt.expression;
      if(call.expression.text==='inspectSessionFormatVersion') {result.push('    inspect_version(root)?;');continue;}
      if(call.expression.text!=='sessionFormatCount') throw Error('Unknown header validator');
      const key=rustString(call.arguments[0].argumentExpression.text), labelSuffix=suffix(call.arguments[1]);
      result.push('    count(field(root,'+key+'), &label_with(label,'+labelSuffix+'))?;');
    } else {
      const key=rustString(stmt.expression.left.expression.argumentExpression.text);
      const kind={string:'Text',boolean:'Bool'}[stmt.expression.right.text];
      if(!kind) throw Error('Unknown header primitive');
      result.push('    if field(root,'+key+').map(JsonRef::kind) != Some(JsonKind::'+kind+') { return Err(failure(label,'+suffix(thrown(stmt))+')); }');
    }
  }
  result.push('    Ok(())','}','');
  return result.join('\n');
}
