import ts from 'typescript';
import {createHash} from 'node:crypto';
import {posix} from 'node:path';
import {browserRuntimeIdentifierAllowed,clientValueSource} from './client-values.mjs';
import {browserModeRead} from './browser-libraries.mjs';
import {moduleSpecifier} from './client-modules.mjs';

// An authored TS entry sometimes inlines or relocates a type while keeping
// every JS statement. Its existing product imports must keep their identity.
export function retainedBrowserValues(adapters,readSource,readTarget,libraries){
  const accepted=new Map(),ambiguous=new Set();
  for(const row of adapters.values()){
    if(row.browserModule||row.browserHook||row.projection||!row.path.endsWith('.ts')||row.path.endsWith('.d.ts'))continue;
    const targets=(row.targets??[]).filter(t=>t.startsWith('app/src/')&&!t.endsWith('.d.ts')&&/\.(?:[cm]?[jt]sx?|svelte)$/.test(t));
    if(targets.length!==1||!targets[0].endsWith('.ts')||posix.normalize(targets[0])!==targets[0])continue;
    const target=targets[0],source=readSource(row),actual=readTarget(target);
    if(source==null||actual==null)continue;
    const js=clientValueSource(source.toString());
    if(js!==clientValueSource(actual.toString()))continue;
    const tree=ts.createSourceFile(row.path+'.js',js,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
    if(tree.parseDiagnostics.length||!ts.isExternalModule(tree)||!tree.statements.some(s=>
      s.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword)||ts.isExportAssignment(s)))continue;
    const external=new Map();
    function supported(n){
      if(ts.isMetaProperty(n)||!browserRuntimeIdentifierAllowed(n)&&!browserModeRead(n)||
        ts.isCallExpression(n)&&n.expression.kind===ts.SyntaxKind.ImportKeyword)return false;
      const literal=moduleSpecifier(n);
      if(literal){
        if(!ts.isStringLiteral(literal)||n.attributes)return false;
        const pin=libraries.pin(literal.text,row.path);
        if(!pin)return false;
        external.set(literal.text,pin);
      }
      return !ts.forEachChild(n,child=>!supported(child)||undefined);
    }
    if(!supported(tree))continue;
    if(accepted.has(target))ambiguous.add(target);
    accepted.set(target,{path:row.path,target,external:[...external.values()],hash:createHash('sha256').update(actual).digest('hex')});
  }
  for(const target of ambiguous)accepted.delete(target);
  return [...accepted.values()];
}
