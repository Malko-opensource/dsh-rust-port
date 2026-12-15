import ts from 'typescript';
import {blob} from './native-host-types.mjs';

const bump=(map,key)=>map.set(key,(map.get(key)??0)+1);
const ordered=m=>Object.fromEntries([...m].sort(([k,a],[l,b])=>b-a||(k<l?-1:k>l?1:0)));

// The caller may supply the exact recorded cohort, including files that have since acquired a native owner.
export function nativeHostImportCensus(inventory,sources,manifest,{candidates}={}){
  const imports=new Map(),initialization=new Map(),statements=new Map(),tracks=new Map(),owners=new Map(manifest.importModules.map(r=>[r.path,r]));
  let scanned=0,sideEffects=0,namespaces=0;
  for(const r of inventory){
    if(candidates?!candidates.has(r.path):!['runtime','shell'].includes(r.track)||r.status!=='requires-rule'||
      !r.diagnostic?.endsWith('ImportDeclaration (runtime value import)'))continue;
    const bytes=sources.get(r.path);if(!bytes||blob(bytes)!==r.blob)throw Error('Census source mismatch '+r.path);
    const f=ts.createSourceFile(r.path,bytes.toString(),ts.ScriptTarget.Latest,true);if(f.parseDiagnostics.length)throw Error('Unparseable census source '+r.path);
    scanned++;bump(tracks,r.track);
    const assigned=owners.get(r.path);bump(initialization,!assigned?'no-native-import-row':assigned.initialization.ready?'ready':assigned.initialization.reason);
    for(const s of f.statements){
      if(ts.isImportDeclaration(s)){
        const c=s.importClause,spec=s.moduleSpecifier.text;if(!c){sideEffects++;continue;}if(c.isTypeOnly)continue;
        if(c.name)bump(imports,spec+'#default');
        if(c.namedBindings){
          if(ts.isNamespaceImport(c.namedBindings))namespaces++;
          else for(const e of c.namedBindings.elements)if(!e.isTypeOnly)bump(imports,spec+'#'+(e.propertyName??e.name).text);
        }
      }else if(ts.isVariableStatement(s))for(const d of s.declarationList.declarations)
        bump(statements,d.initializer&&ts.isCallExpression(d.initializer)?'call-initializer':d.initializer?'initializer:'+ts.SyntaxKind[d.initializer.kind]:'uninitialized-declaration');
      else bump(statements,ts.SyntaxKind[s.kind]);
    }
  }
  return {scanned,tracks:ordered(tracks),imports:ordered(imports),initialization:ordered(initialization),statements:ordered(statements),sideEffects,namespaces};
}
