import ts from 'typescript';
import {createHash} from 'node:crypto';

export const launchPaths=['packages/util/launch-environment/src/index.ts','packages/boot/app-boot/src/index.ts'];
const printer=ts.createPrinter({removeComments:true,newLine:ts.NewLineKind.LineFeed});
const nameOf=node=>ts.isVariableStatement(node)?node.declarationList.declarations[0]?.name?.text:node.name?.text;

function shape(tree,name,hash) {
  const fn=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text===name);
  if(!fn?.body || createHash('sha256').update(printer.printNode(ts.EmitHint.Unspecified,fn.body,tree)).digest('hex').slice(0,16)!==hash)
    throw Error('Unreviewed launch environment behavior '+name);
  return fn;
}
// Lower the launcher's small string-predicate language. Each local has a
// known Rust borrowing form; only a declared set or prefix array is callable.
function policyPredicate(tree,name,target,lists) {
  const fn=tree.statements.find(n=>ts.isFunctionDeclaration(n)&&n.name?.text===name);
  const argument=fn?.parameters[0]?.name;
  if(fn?.parameters.length!==1 || !ts.isIdentifier(argument)) throw Error('Unsupported launch predicate '+name);
  const locals=new Map([[argument.text,'name']]);
  const lines=['pub(super) fn '+target+'(name: &str) -> bool {'];
  const reject=n=>{throw Error('Unsupported launch predicate '+name+' '+n.getText(tree));};
  function string(n,scope,owned=false) {
    if(ts.isIdentifier(n) && scope.has(n.text)) return owned?'('+scope.get(n.text)+').to_owned()':scope.get(n.text);
    if(ts.isCallExpression(n) && ts.isPropertyAccessExpression(n.expression) && n.expression.name.text==='toUpperCase' && !n.arguments.length)
      return '('+string(n.expression.expression,scope)+').to_uppercase()'+(owned?'':'.as_str()');
    return reject(n);
  }
  function predicate(n,scope) {
    if(ts.isParenthesizedExpression(n)) return '('+predicate(n.expression,scope)+')';
    if(ts.isPrefixUnaryExpression(n) && n.operator===ts.SyntaxKind.ExclamationToken) return '!('+predicate(n.operand,scope)+')';
    if(ts.isBinaryExpression(n) && [ts.SyntaxKind.BarBarToken,ts.SyntaxKind.AmpersandAmpersandToken].includes(n.operatorToken.kind))
      return '('+predicate(n.left,scope)+') '+n.operatorToken.getText(tree)+' ('+predicate(n.right,scope)+')';
    if(!ts.isCallExpression(n) || !ts.isPropertyAccessExpression(n.expression) || n.arguments.length!==1) return reject(n);
    const receiver=n.expression.expression,method=n.expression.name.text,arg=n.arguments[0];
    if(method==='has' && ts.isIdentifier(receiver) && receiver.text!=='BOOTSTRAP_PREFIXES' && Object.hasOwn(lists,receiver.text))
      return receiver.text+'.contains(&('+string(arg,scope)+'))';
    if(method==='startsWith') return '('+string(receiver,scope)+').starts_with('+string(arg,scope)+')';
    if(method==='some' && ts.isIdentifier(receiver) && receiver.text==='BOOTSTRAP_PREFIXES' && ts.isArrowFunction(arg) &&
        arg.parameters.length===1 && ts.isIdentifier(arg.parameters[0].name)) {
      const inner=new Map(scope).set(arg.parameters[0].name.text,'*prefix');
      return receiver.text+'.iter().any(|prefix| '+predicate(arg.body,inner)+')';
    }
    return reject(n);
  }
  const body=fn.body?.statements;
  if(!body?.length || !ts.isReturnStatement(body.at(-1))) throw Error('Missing launch predicate result '+name);
  for(const stmt of body.slice(0,-1)) {
    const list=ts.isVariableStatement(stmt)&&stmt.declarationList;
    const local=list?.declarations?.[0];
    if(!list || !(list.flags&ts.NodeFlags.Const) || list.declarations.length!==1 || !ts.isIdentifier(local.name) || !local.initializer) return reject(stmt);
    const id='value_'+locals.size;
    // Bind the owned value before borrowing it in the returned expression.
    lines.push('    let '+id+' = '+string(local.initializer,locals,true)+';');
    locals.set(local.name.text,id+'.as_str()');
  }
  lines.push('    '+predicate(body.at(-1).expression,locals),'}');
  return lines.join('\n');
}
function variable(tree,name) {
  const stmt=tree.statements.find(node=>ts.isVariableStatement(node)&&nameOf(node)===name);
  const init=stmt?.declarationList.declarations[0]?.initializer;
  if(!init) throw Error('Missing launch environment declaration '+name);
  return init;
}
function strings(array) {
  if(!array || !ts.isArrayLiteralExpression(array) || !array.elements.every(ts.isStringLiteral)) throw Error('Expected literal environment names');
  return array.elements.map(node=>node.text);
}
function rustString(text) {
  return JSON.stringify(text).replace(/\\u([0-9a-f]{4})/gi,'\\u{$1}');
}
function message(node,tree) {
  if(ts.isBinaryExpression(node) && node.operatorToken.kind===ts.SyntaxKind.PlusToken)
    return message(node.left,tree)+message(node.right,tree);
  const literal=s=>s.replaceAll('{','{{').replaceAll('}','}}');
  if(ts.isStringLiteralLike(node)) return literal(node.text);
  if(ts.isTemplateExpression(node)) return literal(node.head.text)+node.templateSpans.map(s=>{
    const variable={binName:'bin',name:'name',path:'path',homeEnv:'home_file',upper:'upper',remedy:'remedy',error:'error'}[s.expression.getText(tree).replace(/^String\(error\)$/,'error')];
    if(!variable) throw Error('Unrecognized environment diagnostic field');
    return '{'+variable+'}'+literal(s.literal.text);
  }).join('');
  throw Error('Unsupported launch environment diagnostic '+node.getText(tree));
}
export function launchContract(sources) {
  const [snapshot,boot]=launchPaths.map(path=>ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true));
  const rank=strings(variable(snapshot,'SOURCE_ORDER'));
  const variants=new Map([['process','Process'],['project-env','Project'],['user-env','User']]);
  if(rank.length!==3 || new Set(rank).size!==3 || rank.some(s=>!variants.has(s))) throw Error('Invalid launch environment ranks');
  const key=variable(snapshot,'DSH_LAUNCH_ENVIRONMENT_KEY');
  if(!ts.isStringLiteral(key)) throw Error('Unsupported launch environment context name');
  for(const [fn,hash] of Object.entries({lookupKey:'95f8b2a714a1a6b7',createLaunchEnvironmentSnapshot:'7b4e577386c4013a',launchEnvironmentOf:'ddc79bdd4fd747f2'})) shape(snapshot,fn,hash);
  const ssh=shape(snapshot,'launchedThroughSsh','46898b547a61c5ac');
  const markers=strings(ssh.body.statements[0].expression.expression.expression);
  const lists={};
  for(const name of ['BOOTSTRAP_NAMES','BOOTSTRAP_PREFIXES','HOME_LAYER_PROXY_NAMES','HOME_LAYER_ENDPOINT_NAMES']) {
    let init=variable(boot,name);
    if(name!=='BOOTSTRAP_PREFIXES') {
      if(!ts.isNewExpression(init)||init.expression.getText(boot)!=='Set'||init.arguments?.length!==1) throw Error('Unsupported launch environment name set');
      init=init.arguments[0];
    }
    lists[name]=strings(init);
  }
  const homeRoute=policyPredicate(boot,'isHomeLayerRouteName','is_home_route',lists);
  const bootstrapOnly=policyPredicate(boot,'isBootstrapOnly','is_bootstrap_only',lists);
  shape(boot,'loadLayeredEnv','bae4d9aafa88ce5b');
  const read=shape(boot,'readEnvLayer','52377b736160947c');
  const loop=read.body.statements.find(ts.isForOfStatement).statement;
  const remedy=variable(loop,'remedy');
  const fail=loop.statements.find(ts.isThrowStatement).expression.arguments[0];
  const warn=read.body.statements.find(ts.isTryStatement).catchClause.block.statements[0].thenStatement.statements[0].expression.arguments[0];
  const lines=[
    '// Generated from the pinned launcher and launch-environment service.',
    'use super::Source;',
    'pub const CONTEXT_KEY: &str = '+rustString(key.text)+';',
    'pub(super) const ORDER: [Source; 3] = ['+rank.map(s=>'Source::'+variants.get(s)).join(', ')+'];',
    ...Object.entries({...lists,SSH_MARKERS:markers}).map(([name,values])=>'pub(super) const '+name+': &[&str] = &['+values.map(rustString).join(', ')+'];'),
    homeRoute,bootstrapOnly,
    'pub(super) fn denied(bin: &str, path: &str, home_file: &str, name: &str, upper: &str, home_route: bool) -> String {',
    '    let remedy = if home_route { format!('+rustString(message(remedy.whenTrue,boot))+') }',
    '        else if HOME_LAYER_ENDPOINT_NAMES.contains(&upper) { format!('+rustString(message(remedy.whenFalse.whenTrue,boot))+') }',
    '        else { format!('+rustString(message(remedy.whenFalse.whenFalse,boot))+') };',
    '    format!('+rustString(message(fail,boot))+')','}',
    'pub(super) fn read_warning(bin: &str, error: &str) -> String { format!('+rustString(message(warn,boot))+') }',''
  ];
  return lines.join('\n');
}
