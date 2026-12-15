import {createHash} from 'node:crypto';
import ts from 'typescript';

const K=ts.SyntaxKind;
const has=(n,k)=>n.modifiers?.some(m=>m.kind===k);
const exported=n=>has(n,K.ExportKeyword);
const parse=(path,raw)=>ts.createSourceFile(path,raw,ts.ScriptTarget.Latest,true);
const gitBlob=raw=>createHash('sha1').update('blob '+raw.length+'\0').update(raw).digest('hex');
const options={target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext,removeComments:true};
const print=ts.createPrinter({removeComments:true});
const erased=n=>ts.isInterfaceDeclaration(n)||ts.isTypeAliasDeclaration(n);

function declarations(tree,name) {
  return tree.statements.filter(n=>ts.isModuleDeclaration(n)&&ts.isIdentifier(n.name)&&n.name.text===name);
}

function namespaceShape(n,source=false) {
  if(!ts.isIdentifier(n.name)||!n.body||!ts.isModuleBlock(n.body)||n.flags&ts.NodeFlags.GlobalAugmentation)return;
  if(n.modifiers?.some(m=>![K.ExportKeyword,K.DeclareKeyword].includes(m.kind)))return;
  const out=[];
  for(const s of n.body.statements){
    if(!erased(s)||!ts.isIdentifier(s.name)||source&&!exported(s)||
       s.modifiers?.some(m=>m.kind!==K.ExportKeyword))return;
    out.push([s.name.text,ts.SyntaxKind[s.kind]]);
  }
  return out;
}
function mergedValues(tree,name) {
  return tree.statements.filter(s=>s.name?.text===name && !ts.isModuleDeclaration(s) && !erased(s)).map(s=>{
    if(!exported(s) || !ts.isClassDeclaration(s)&&!ts.isFunctionDeclaration(s)&&!ts.isEnumDeclaration(s))return 'unsupported';
    return ts.SyntaxKind[s.kind];
  });
}
function runtimeTokens(path,source) {
  const emit=ts.transpileModule(source,{fileName:path,compilerOptions:options,reportDiagnostics:true});
  if(emit.diagnostics.some(d=>d.category===ts.DiagnosticCategory.Error))return;
  const js=ts.createSourceFile('runtime.js',emit.outputText,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
  return js.statements.filter(s=>!(ts.isExportDeclaration(s)&&!s.moduleSpecifier&&s.exportClause&&
    ts.isNamedExports(s.exportClause)&&!s.exportClause.elements.length)).map(s=>print.printNode(ts.EmitHint.Unspecified,s,js)).join('\n');
}

// These nodes describe the public type members of the original binding. The
// emitted declaration is retained at its existing module path, so imports,
// default aliases and class/namespace merging all use one TypeScript symbol.
export function qualifiedTypeNamespaces(path,source,tree,project) {
  const proved=new Set();
  const names=new Set(tree.statements.filter(s=>ts.isModuleDeclaration(s)&&ts.isIdentifier(s.name)&&exported(s)).map(s=>s.name.text));
  if(!names.size||!project||project.path!==path)return proved;
  const raw=Buffer.from(source);
  if(gitBlob(raw)!==project.sourceBlob)return proved;
  const original=parse(path,raw.toString('utf8')),canonical=parse('canonical.d.ts',project.sourceDeclaration??project.declaration);
  if(original.parseDiagnostics.length||canonical.parseDiagnostics.length||!ts.isExternalModule(original)||
     !ts.isExternalModule(canonical)||!ts.isExternalModule(tree))return proved;
  let emitted;
  for(const name of names) {
    const input=declarations(original,name),expected=declarations(canonical,name),actual=declarations(tree,name);
    if(!input.length||input.length!==expected.length||actual.length!==expected.length||
       [...input,...expected,...actual].some(n=>!exported(n)))continue;
    const shape=ns=>ns.map(n=>namespaceShape(n));
    const declared=shape(expected),observed=shape(actual),origin=input.map(n=>namespaceShape(n,true));
    if([...declared,...observed,...origin].includes(undefined)||
       JSON.stringify(declared)!==JSON.stringify(observed)||JSON.stringify(declared)!==JSON.stringify(origin))continue;
    // A routed type may point directly to a proven owner through an imported
    // name. Keep the namespace member declarations themselves byte-equivalent
    // modulo comments, whitespace and printer normalization.
    const members=(ns,t)=>ns.map(n=>n.body.statements.map(s=>print.printNode(ts.EmitHint.Unspecified,s,t)));
    if(JSON.stringify(members(expected,canonical))!==JSON.stringify(members(actual,tree)))continue;
    const peers=mergedValues(original,name);
    if(peers.includes('unsupported')||JSON.stringify(peers)!==JSON.stringify(mergedValues(canonical,name))||
       JSON.stringify(peers)!==JSON.stringify(mergedValues(tree,name)))continue;
    let stripped=raw.toString('utf8');
    for(const n of [...input].reverse())stripped=stripped.slice(0,n.getStart(original))+stripped.slice(n.end);
    emitted??=runtimeTokens(path,raw.toString('utf8'));
    if(emitted===undefined||runtimeTokens(path,stripped)!==emitted)continue;
    for(const n of actual)proved.add(n);
  }
  return proved;
}
