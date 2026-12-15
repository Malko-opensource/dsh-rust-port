import ts from 'typescript';
import {createHash} from 'node:crypto';
import {rustString} from './contracts.mjs';
export const pathsModule='apps/desktop/src/paths.ts',projectModule='apps/desktop/src/project-manager.ts';
function parse(sources,path){
  const t=ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true);
  if(t.parseDiagnostics.length)throw Error('Invalid desktop profile source '+path);
  return t;
}
export function desktopProfileOwnership(sources){
  const source=parse(sources,pathsModule),project=parse(sources,projectModule);
  const fn=source.statements.find(s=>ts.isFunctionDeclaration(s)&&s.name.text==='resolveDesktopPaths');
  if(fn?.parameters[0]?.initializer?.getText(source)!=='resolveDshHome()'||fn.parameters.length!==1||fn.body.statements.length!==1)throw Error('Unknown desktop home binding');
  const [ret]=fn.body.statements;
  if(!ts.isReturnStatement(ret)||!ts.isObjectLiteralExpression(ret.expression))throw Error('Unknown DesktopPaths return');
  const paths=new Map();for(const p of ret.expression.properties){
    const call=p.initializer;
    if(!ts.isPropertyAssignment(p)||!ts.isCallExpression(call)||call.expression.getText(source)!=='join'||call.arguments[0]?.getText(source)!==fn.parameters[0].name.text)throw Error('Unknown profile path operation');
    const tail=call.arguments.slice(1);
    if(!tail.length||tail.some(n=>!ts.isStringLiteral(n)||!/^[a-zA-Z0-9_-]+$/.test(n.text)))throw Error('Unexpected profile path segment');
    paths.set(p.name.text,tail.map(n=>n.text));
  }
  if(paths.size!==2||!paths.has('profile')||!paths.has('lock'))throw Error('Unknown desktop path fields');
  const method=project.statements.find(n=>ts.isClassDeclaration(n)&&n.name?.text==='DesktopProjectManager')?.members.find(m=>m.name?.text==='withLock');
  if(!method?.body)throw Error('Missing profile ownership method');
  const changes=[],values={};
  const rewrite=(n,key,v,placeholder)=>{if(key in values)throw Error('Ambiguous profile lock '+key);values[key]=v;changes.push([n.getStart(project)-method.getStart(project),n.end-method.getStart(project),placeholder]);};
  function visit(n){
    if(ts.isCallExpression(n)&&n.expression.getText(project)==='join'&&n.arguments[0]?.getText(project)==='realpathSync(this.paths.profile)'){
      const name=n.arguments[1];if(!ts.isStringLiteral(name)||!/^[a-zA-Z0-9_-]+$/.test(name.text))throw Error('Unexpected desktop lock name');rewrite(name,'name',name.text,"'lockName'");
    }
    if(ts.isNewExpression(n)&&n.expression.getText(project)==='Error'){
      const msg=n.arguments?.[0];if(!msg||!ts.isStringLiteral(msg))throw Error('Unknown desktop lock error');
      const key=values.invalid===undefined?'invalid':'active';rewrite(msg,key,msg.text,"'error'");
    }
    ts.forEachChild(n,visit);
  }
  visit(method);
  const segments=paths.get('profile');
  if(!values.active||JSON.stringify([...segments,values.name])!==JSON.stringify(paths.get('lock')))throw Error('Inconsistent desktop lock path');
  let code=method.getText(project);
  for(const [a,b,v] of changes.sort((a,b)=>b[0]-a[0]))code=code.slice(0,a)+v+code.slice(b);
  const reviewed=ts.createSourceFile(projectModule,'class Owner{'+code+'}',ts.ScriptTarget.Latest,true);
  const hash=createHash('sha256').update(ts.createPrinter({removeComments:true,newLine:ts.NewLineKind.LineFeed}).printFile(reviewed)).digest('hex');
  if(hash!=='ed5d5ce01ef84bbc0695eab0445505049a50546d1d76c13d63c50f56d916420f')throw Error('Unreviewed desktop lock flow '+hash);
  return ['use std::path::{Path,PathBuf};',
    'pub(super) fn profile(home:&Path)->PathBuf{home'+segments.map(s=>'.join('+rustString(s)+')').join('')+'}',
    'pub(super) const LOCK_NAME:&str='+rustString(values.name)+';',
    'pub(super) const INVALID:&str='+rustString(values.invalid)+';',
    'pub(super) const ACTIVE:&str='+rustString(values.active)+';'].join('\n')+'\n';
}
