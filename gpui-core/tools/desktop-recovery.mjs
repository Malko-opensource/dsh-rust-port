import ts from 'typescript';
import {rustString} from './contracts.mjs';

export const recoveryPaths={
  project:'apps/desktop/src/project-manager.ts', recovery:'apps/desktop/src/fatal-recovery.ts',
  report:'apps/desktop/src/crash-report.ts', sanitize:'packages/boot/app-boot/src/profile-sanitize.ts',
};

// These templates have only package constants and integer arithmetic as inputs.
// Refuse any new interpolation or expression rather than evaluating product code.
function literal(node, values) {
  if(ts.isStringLiteralLike(node)) return node.text;
  if(ts.isNumericLiteral(node)) return Number(node.text);
  if(ts.isIdentifier(node) && values.has(node.text)) return values.get(node.text);
  if(ts.isTemplateExpression(node)) return node.head.text+
    node.templateSpans.map(part=>literal(part.expression,values)+part.literal.text).join('');
  if(ts.isBinaryExpression(node) && node.operatorToken.kind===ts.SyntaxKind.AsteriskToken)
    return literal(node.left,values)*literal(node.right,values);
  throw Error('Unsupported desktop literal '+node.getText());
}
function variables(file) {
  const all=new Map();
  function visit(n) {
    if(ts.isVariableDeclaration(n) && n.initializer && ts.isIdentifier(n.name)) {
      const name=n.name.text;
      if(!all.has(name)) all.set(name,[]);
      all.get(name).push(n.initializer);
    }
    ts.forEachChild(n,visit);
  }
  visit(file);
  return name=>{
    if(all.get(name)?.length!==1) throw Error('Missing or ambiguous desktop constant '+name);
    return all.get(name)[0];
  };
}
export function desktopRecoveryContract(sources) {
  const read=path=>{
    const file=ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true);
    if(file.parseDiagnostics.length) throw Error('Invalid desktop input '+path);
    return file;
  };
  const project=read(recoveryPaths.project), get=variables(project);
  const values=new Map(['WORKSPACE_SETTINGS','CORE_BUILD_PACKAGE'].map(k=>[k,literal(get(k),new Map())]));
  const legacy=literal(get('legacy'),values);
  const workspace=project.statements.find(s=>s.name?.text==='workspaceFile');
  const returned=workspace.body.statements.find(s=>ts.isIfStatement(s) && s.expression.getText(project)==='entries.length === 0');
  if(!returned || !ts.isReturnStatement(returned.thenStatement)) throw Error('Unknown empty Workspace manifest');
  const normal=literal(returned.thenStatement.expression,values);
  const recoverySource=read(recoveryPaths.recovery);
  const recovery=variables(recoverySource), report=variables(read(recoveryPaths.report));
  const sanitize=variables(read(recoveryPaths.sanitize));
  const backup=sanitize('backupBase');
  if(!ts.isTemplateExpression(backup) || backup.head.text || backup.templateSpans.length!==2
    || backup.templateSpans[0].expression.getText()!=='patchPath'
    || backup.templateSpans[1].expression.getText()!=='Date.now()' || backup.templateSpans[1].literal.text)
    throw Error('Unknown profile backup naming');
  function regex(expr) {
    const result=/^\/(.*)\/u$/.exec(expr.getText());
    if(!result) throw Error('Unknown desktop matching flags');
    return result[1];
  }
  const address=recovery('addressInUse');
  if(!ts.isCallExpression(address) || !ts.isPropertyAccessExpression(address.expression) || address.expression.name.text!=='test') throw Error('Unsupported address diagnostic');
  const match=regex(report('CRASH_REPORT_NAME')).replaceAll('\\d','[0-9]');
  const selection=recovery('buttons');
  const operations={exitApplication:'Exit',restartApplication:'Restart',disableThirdPartyPlugins:'Disable'};
  if(!ts.isConditionalExpression(selection) || selection.condition.getText()!=='addressInUse') throw Error('Unsupported recovery choices');
  function menu(items){
    if(!ts.isArrayLiteralExpression(items)) throw Error('Expected recovery choices');
    return items.elements.map(node=>{
      if(!ts.isPropertyAccessExpression(node) || node.expression.getText()!=='messages' || !Object.hasOwn(operations,node.name.text))
        throw Error('Unsupported recovery action '+node.getText());
      return '(m.'+node.name.text+',Action::'+operations[node.name.text]+')';
    }).join(',');
  }
  const options=[];
  function scan(node) {
    if(ts.isCallExpression(node) && node.expression.getText()==='this.operations.show') options.push(node.arguments[0]);
    ts.forEachChild(node,scan);
  }
  scan(recoverySource);
  if(options.length!==1 || !ts.isObjectLiteralExpression(options[0])) throw Error('Expected one recovery dialog');
  const buttonId=name=>literal(options[0].properties.find(p=>p.name?.getText()===name).initializer,values);
  const constants=[
    ['DEFAULT_BUTTON',buttonId('defaultId')],['CANCEL_BUTTON',buttonId('cancelId')],
    ['LEGACY_WORKSPACE',legacy],['CURRENT_WORKSPACE',normal],['BACKUP_SEPARATOR',backup.templateSpans[0].literal.text],
    ['REPORT_PREFIX',literal(report('CRASH_REPORT_PREFIX'),values)],['REPORT_PATTERN',match],
    ['ADDRESS_PATTERN','(?-u:'+regex(address.expression.expression)+')'],
    ...['CRASH_REPORT_WAIT_MS','DETAIL_BUDGET','DETAIL_TAIL_LINES'].map(k=>[k,literal(recovery(k),values)]),
    ...['CRASH_REPORTS_RETAINED','RENDERER_CONSOLE_MAX_BYTES','ERROR_SECTION_MAX_CHARS'].map(k=>[k,literal(report(k),values)]),
  ];
  return constants.map(([key,value])=>typeof value==='string'
    ? 'pub const '+key+': &str = '+rustString(value)+';'
    : 'pub const '+key+': usize = '+value+';').join('\n')+'\n'
    +'pub(super) fn buttons(m: &\'static super::DesktopMessages, address:bool) -> Vec<(&\'static str,super::Action)> {\n'
    +'use super::Action; if address {vec!['+menu(selection.whenTrue)+']} else {vec!['+menu(selection.whenFalse)+']}\n}\n';
}
