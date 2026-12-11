import ts from 'typescript';
import {clientDeclaration} from './client-values.mjs';

const base='packages/client/connection/src/', dest='app/src/connection/';
function facets(path,source,names) {
  const tree=ts.createSourceFile(path,source.toString(),ts.ScriptTarget.Latest,true);
  const nodes=tree.statements.filter(n=>(ts.isInterfaceDeclaration(n)||ts.isTypeAliasDeclaration(n))&&names.includes(n.name.text));
  if(tree.parseDiagnostics.length||nodes.length!==names.length)throw Error('Missing connection type declarations in '+path);
  return nodes.map(n=>n.getText(tree)).join('\n')+'\n';
}

export function connectionTypes(sources) {
  const out=new Map();
  for(const [input,file,types] of [
    ['rpc.ts','wire-types',['ClientConnectionRpc','ConnectionRpcResult','ConnectionRpcFailure']],
    ['recovery-config.ts','recovery-types',['ConnectionRecoveryConfig']],
  ])out.set(dest+file+'.d.ts',facets(base+input,sources.get(base+input),types));
  for(const [name,file,spec,ref] of [
    ['connection','controller','../recovery-config.ts','./recovery-types.js'],
    ['rpc','rpc','../rpc.ts','./wire-types.js'],
  ]) {
    const path=base+'client/'+name+'.ts';
    const text=clientDeclaration(path,sources.get(path).toString());
    if(!text)throw Error('Cannot emit public connection declaration '+path);
    const tree=ts.createSourceFile(name+'.d.ts',text,ts.ScriptTarget.Latest,true);
    let code=text;
    const imports=tree.statements.filter(n=>n.moduleSpecifier).reverse();
    if(!imports.length)throw Error('Missing connection public dependency '+name);
    for(const d of imports){
      if(d.moduleSpecifier.text!==spec)throw Error('Unreviewed connection type '+d.moduleSpecifier.text);
      code=code.slice(0,d.moduleSpecifier.getStart(tree))+JSON.stringify(ref)+code.slice(d.moduleSpecifier.end);
    }
    out.set(dest+file+'.d.ts',code);
  }
  return out;
}
