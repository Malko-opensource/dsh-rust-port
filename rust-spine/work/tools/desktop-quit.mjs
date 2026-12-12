import ts from 'typescript';
import { createHash } from 'node:crypto';
import { runInNewContext } from 'node:vm';

const updatePath='apps/desktop-host/src/update-tasks.ts';
const inspectionPath='apps/desktop-host/src/quit-inspection.ts';
const dialogPath='apps/desktop/src/quit-confirmation.ts';
const localePath='apps/desktop/src/locale.ts';
const processPath='apps/desktop/src/host-process.ts';
const shellPath='apps/desktop/src/main.ts',hostPath='apps/desktop-host/src/index.ts';
export const quitSources=[updatePath,inspectionPath,dialogPath,localePath,processPath,shellPath,hostPath];

function treeFor(sources,path) {
  const tree=ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true);
  if(tree.parseDiagnostics.length) throw Error('Invalid desktop quit source: '+path);
  return tree;
}
function named(tree,name) {
  const node=tree.statements.find(n=>n.name?.getText(tree)===name);
  if(!node) throw Error('Missing quit declaration: '+name);
  return node;
}
function jsModule(source) {
  const exports={};
  const code=ts.transpileModule(source,{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.CommonJS}}).outputText;
  runInNewContext(code,{exports},{timeout:1000});
  return exports;
}
function shape(node,tree,replacements=new Map()) {
  const rewrite=ctx=>root=>{
    const visit=child=>replacements.has(child)?ts.factory.createIdentifier(replacements.get(child)):ts.visitEachChild(child,visit,ctx);
    return ts.visitNode(root,visit);
  };
  const result=ts.transform(node,[rewrite]);
  try {
    const source=ts.createPrinter({removeComments:true}).printNode(ts.EmitHint.Unspecified,result.transformed[0],tree);
    const scanner=ts.createScanner(ts.ScriptTarget.Latest,true,ts.LanguageVariant.Standard,source);
    const tokens=[];
    while(scanner.scan()!==ts.SyntaxKind.EndOfFileToken) tokens.push(scanner.getTokenText());
    return createHash('sha256').update(JSON.stringify(tokens)).digest('hex');
  } finally { result.dispose(); }
}
function checked(name,actual,expected) {
  if(actual!==expected) throw Error('Unreviewed desktop '+name+' shape: '+actual);
}
function arrow(tree,expr) {
  if (!ts.isCallExpression(expr) || !ts.isPropertyAccessExpression(expr.expression) ||
      expr.expression.name.text!=='some' || expr.arguments.length!==1 || !ts.isArrowFunction(expr.arguments[0]))
    throw Error('Unsupported task iteration: '+expr.getText(tree));
  return expr.arguments[0];
}
const operators=new Map([
  [ts.SyntaxKind.EqualsEqualsEqualsToken,'=='],[ts.SyntaxKind.ExclamationEqualsEqualsToken,'!='],
  [ts.SyntaxKind.GreaterThanToken,'>'],[ts.SyntaxKind.GreaterThanEqualsToken,'>='],
  [ts.SyntaxKind.LessThanToken,'<'],[ts.SyntaxKind.LessThanEqualsToken,'<='],
  [ts.SyntaxKind.BarBarToken,'||'],[ts.SyntaxKind.AmpersandAmpersandToken,'&&']
]);
function predicate(node,tree,fields) {
  if(ts.isParenthesizedExpression(node)) return predicate(node.expression,tree,fields);
  if(ts.isBinaryExpression(node) && operators.has(node.operatorToken.kind)) {
    const op=operators.get(node.operatorToken.kind);
    const l=predicate(node.left,tree,fields), r=predicate(node.right,tree,fields);
    const logical=op==='&&'||op==='||';
    if(l.type!==r.type || (logical && l.type!=='bool') || (!logical && !['==','!='].includes(op) && l.type!=='count'))
      throw Error('Unsupported task predicate comparison: '+node.getText(tree));
    return {type:'bool',code:'('+l.code+' '+op+' '+r.code+')'};
  }
  if (ts.isStringLiteral(node) && /^[A-Za-z][A-Za-z-]*$/.test(node.text)) return {type:'str',code:JSON.stringify(node.text)};
  if (ts.isNumericLiteral(node) && Number.isSafeInteger(Number(node.text)) && Number(node.text)>=0) return {type:'count',code:String(Number(node.text))+'u64'};
  const field=fields[node.getText(tree)];
  if (!field) throw Error('Unsupported task predicate field: '+node.getText(tree));
  return field;
}
function sourcePredicates(tree) {
  const fn=named(tree,'hasDesktopActiveTasks');
  const expr=fn.body?.statements[0]?.expression;
  if(!expr || !ts.isBinaryExpression(expr)) throw Error('Missing desktop task predicates');
  const agent=arrow(tree,expr.left).body;
  const job=arrow(tree,arrow(tree,expr.right).body).body;
  checked('roster iteration',shape(fn,tree,new Map([[agent,'agentPredicate'],[job,'jobPredicate']])),'9e696ec0cb84131057c57b52877998ccab9bc2cebe61045deaf330a59afa7003');
  const agentBody=predicate(agent,tree,{
    'agent.status':{type:'str',code:'agent.status.as_str()'},
    'agent.inbox.nextTurn.length':{type:'count',code:'agent.next_turn'},
    'agent.inbox.nextStep.length':{type:'count',code:'agent.next_step'}
  });
  const jobBody=predicate(job,tree,{'job.status':{type:'str',code:'status'}});
  if(agentBody.type!=='bool' || jobBody.type!=='bool') throw Error('Expected boolean desktop task predicates');
  return {agent:agentBody.code.slice(1,-1),job:jobBody.code.slice(1,-1)};
}
function inspectionPolicy(tree) {
  const fn=named(tree,'installDesktopQuitInspection');
  let activity;
  function visit(n) {
    if(ts.isCallExpression(n) && ts.isPropertyAccessExpression(n.expression) && n.expression.getText(tree)==='activity.some') activity=arrow(tree,n).body;
    ts.forEachChild(n,visit);
  }
  visit(fn);
  if(!activity) throw Error('Missing session activity predicate');
  checked('session inspection',shape(fn,tree,new Map([[activity,'activityPredicate']])),'753cf4e0d701d28c4c5b9c94dfeb35ebd575e1ab9a5704212b445db314956746');
  const test=predicate(activity,tree,{'entry.kind':{type:'str',code:'kind'}});
  if(test.type!=='bool') throw Error('Expected boolean activity predicate');
  return test.code.slice(1,-1);
}
function readDeadline(tree) {
  const name='QUIT_INSPECTION_DEADLINE_MS';
  const declaration=tree.statements.filter(ts.isVariableStatement).flatMap(n=>[...n.declarationList.declarations]).find(n=>n.name.getText(tree)===name);
  if(!ts.isNumericLiteral(declaration?.initializer)) throw Error('Missing host inspection deadline');
  const timeout=Number(declaration.initializer.text);
  if(!Number.isSafeInteger(timeout)||timeout<=0) throw Error('Invalid host inspection deadline');
  return timeout;
}
export function quitWindowPolicy(sources) {
  const shell=treeFor(sources,shellPath), host=treeFor(sources,hostPath);
  function unique(tree,match) {
    const found=[];
    function visit(node) {
      if(match(node)) found.push(node);
      ts.forEachChild(node,visit);
    }
    visit(tree);
    if(found.length!==1) throw Error('Unreviewed desktop quit owner');
    return found[0];
  }
  const installation=unique(host,node=>ts.isBinaryExpression(node) &&
    node.operatorToken.kind===ts.SyntaxKind.EqualsToken && node.left.getText()==='control.quitInspection');
  if(installation.right.getText()!=='installDesktopQuitInspection(ctx)') throw Error('Unreviewed Host quit inspector');

  const confirmation=unique(shell,node=>ts.isNewExpression(node) && node.expression.getText()==='DesktopQuitConfirmation');
  const inspect=confirmation.arguments?.[0]?.properties?.find(prop=>prop.name?.text==='inspect');
  if(!inspect || !ts.isPropertyAssignment(inspect) || !ts.isArrowFunction(inspect.initializer) ||
     inspect.initializer.body.getText()!=='backend.host?.inspectQuit()') throw Error('Unreviewed desktop quit lookup');

  const finish=unique(shell,node=>ts.isVariableDeclaration(node) && node.name.text==='finishQuit').initializer;
  const list=finish.body.statements;
  const drain=list.findIndex(statement=>{
    if(!ts.isExpressionStatement(statement) || !ts.isVoidExpression(statement.expression)) return false;
    const then=statement.expression.expression;
    if(!ts.isCallExpression(then) || !ts.isPropertyAccessExpression(then.expression) ||
       then.expression.name.text!=='then') return false;
    const all=then.expression.expression;
    if(!ts.isCallExpression(all) || all.expression.getText()!=='Promise.all' || all.arguments.length!==1) return false;
    const guarded=all.arguments[0];
    if(!ts.isCallExpression(guarded) || !ts.isPropertyAccessExpression(guarded.expression) ||
       guarded.expression.name.text!=='map') return false;
    const tasks=guarded.expression.expression;
    return ts.isArrayLiteralExpression(tasks) && tasks.elements.some(item=>ts.isCallExpression(item) &&
      ts.isPropertyAccessExpression(item.expression) && item.expression.expression.getText()==='backend.close()');
  });
  const owners=new Map([['welcomeWindow','Welcome'],['mainWindow','Main']]);
  const windows=[];
  for(const [index,statement] of list.entries()) {
    if(!ts.isIfStatement(statement) || !ts.isExpressionStatement(statement.thenStatement)) continue;
    const hide=statement.thenStatement.expression;
    if(!ts.isCallExpression(hide) || !ts.isPropertyAccessExpression(hide.expression) || hide.expression.name.text!=='hide') continue;
    const name=hide.expression.expression.getText(), kind=owners.get(name);
    if(!kind || hide.arguments.length || statement.elseStatement || index>=drain ||
       statement.expression.getText()!==name+' !== undefined && !'+name+'.isDestroyed()')
      throw Error('Unreviewed desktop quit window lifetime');
    windows.push(kind);
  }
  if(windows.length!==owners.size || new Set(windows).size!==owners.size) throw Error('Incomplete desktop quit window cleanup');
  return windows;
}
export async function desktopQuitContract(sources) {
  const {agent,job}=sourcePredicates(treeFor(sources,updatePath));
  const activity=inspectionPolicy(treeFor(sources,inspectionPath));
  const deadline=readDeadline(treeFor(sources,processPath));
  const dialogTree=treeFor(sources,dialogPath);
  const cls=named(dialogTree,'DesktopQuitConfirmation');
  checked('confirmation',shape(cls,dialogTree),'48ec66bd5bcf962f388644861d7f30ab58973ab1b85cb20e510db752984e137c');
  const {DesktopQuitConfirmation}=jsModule(dialogTree.getFullText());
  const locales=jsModule(sources.get(localePath).toString());
  const keys=new Proxy({}, {get:(_,key)=>String(key)});
  const details=[];
  let prototype;
  // No host, lookup failure, then index 2 + active + 2*scheduled.
  for (const mode of ['absent','unknown',0,1,2,3]) {
    let shown;
    const confirmation=new DesktopQuitConfirmation({locale:()=>({messages:keys}),platform:'win32',icon:'original-icon',
      inspect:()=>mode==='absent'?undefined:mode==='unknown'?Promise.reject(Error('unknown')):Promise.resolve({activeTasks:!!(mode&1),scheduledTasks:!!(mode&2)}),
      focus:()=>{},show:async options=>{shown=options;return {response:options.cancelId};}});
    const approved=await confirmation.confirm();
    if (approved!==!shown) throw Error('Unsupported quit cancellation');
    details.push(shown?.detail);
    if(!shown) continue;
    if(shown.type!=='none'||shown.noLink!==true||shown.icon!=='original-icon'||shown.buttons.length!==2||shown.defaultId!==0||shown.cancelId!==1)
      throw Error('Unsupported Windows quit dialog');
    prototype=shown;
  }
  if(!prototype) throw Error('Missing Windows quit dialog');
  const rows=[];
  for(const [name,values] of Object.entries(locales).filter(([,value])=>value && typeof value==='object')) {
    const id=locales.resolveDesktopLocale(name).id;
    const text=key=>{if(typeof values[key]!=='string') throw Error('Missing quit copy: '+key);return JSON.stringify(values[key]);};
    rows.push('    QuitCopy { id: '+JSON.stringify(id)+', title: '+text(prototype.title)+', message: '+text(prototype.message)+
      ', buttons: ['+prototype.buttons.map(text).join(', ')+'], details: ['+details.map(key=>key===undefined?'None':'Some('+text(key)+')').join(', ')+'] },');
  }
  const rust=['// Generated from the pinned desktop host task predicates.','use super::AgentView;',
    'pub const DEADLINE_MS: u64 = '+deadline+';',
    'pub fn active_agent(agent: &AgentView) -> bool { '+agent+' }',
    'pub fn active_job(status: &str) -> bool { '+job+' }',
    'pub fn scheduled_activity(kind: &str) -> bool { '+activity+' }',''].join('\n');
  const windows=quitWindowPolicy(sources);
  const copy=['// Generated from the Windows confirmation and its locale dictionaries.',
    'pub enum QuitWindow { Welcome, Main }','pub const HIDE_BEFORE_CLEANUP: &[QuitWindow] = &['+windows.map(w=>'QuitWindow::'+w).join(', ')+'];',
    "pub struct QuitCopy { pub id: &'static str, pub title: &'static str, pub message: &'static str, pub buttons: [&'static str; 2], pub details: [Option<&'static str>; 6] }",
    'pub const WINDOWS: &[QuitCopy] = &[',...rows,'];',''].join('\n');
  return {rust,copy};
}
