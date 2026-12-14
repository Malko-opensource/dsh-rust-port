import ts from 'typescript';
import {createHash} from 'node:crypto';
import {posix} from 'node:path';
import {browserDeclarations} from './browser-declarations.mjs';

const K=ts.SyntaxKind,unproven=Symbol('unproven projection owner');
const need=x=>{if(!x)throw unproven;return x;};
const normalName=n=>typeof n==='string'&&/^[A-Za-z_$][A-Za-z0-9_$]*$/.test(n);
const exported=s=>s.modifiers?.some(m=>m.kind===K.ExportKeyword);
const defaulted=s=>s.modifiers?.some(m=>m.kind===K.DefaultKeyword);

// A partial projection cannot satisfy inspection of the namespace, the default
// export, or a request for side effects. Apply this to every occurrence of the
// source specifier, including named outbound re-exports from the consumer.
export function projectionRequestNames(node){
  if(node.attributes||!node.moduleSpecifier||!ts.isStringLiteralLike(node.moduleSpecifier))return;
  let list;
  if(ts.isImportDeclaration(node)){
    const c=node.importClause;
    if(!c||c.isTypeOnly||c.name||c.phaseModifier||!c.namedBindings||!ts.isNamedImports(c.namedBindings))return;
    list=c.namedBindings.elements;
  }else if(ts.isExportDeclaration(node)){
    if(node.isTypeOnly||!node.exportClause||!ts.isNamedExports(node.exportClause))return;
    list=node.exportClause.elements;
  }else return;
  const names=list.filter(e=>!e.isTypeOnly).map(e=>(e.propertyName??e.name).text);
  if(!names.length||names.includes('default'))return;
  return [...new Set(names)];
}

const create=(path,text,kind)=>ts.createSourceFile(path,text,ts.ScriptTarget.Latest,true,kind);
const fromPath=(base,spec)=>/^\.{1,2}\//.test(spec)&&posix.normalize(posix.join(posix.dirname(base),spec));
const rawJs=(path,source)=>ts.transpileModule(source,{fileName:path,compilerOptions:{
  target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext,jsx:ts.JsxEmit.Preserve,verbatimModuleSyntax:true,removeComments:true,
}}).outputText;
function literalAllocation(n){
  if(!n)return false;
  if(ts.isStringLiteralLike(n)||ts.isNumericLiteral(n)||ts.isBigIntLiteral(n)||ts.isRegularExpressionLiteral(n)||
    [K.TrueKeyword,K.FalseKeyword,K.NullKeyword].includes(n.kind))return true;
  if(ts.isParenthesizedExpression(n))return literalAllocation(n.expression);
  if(ts.isPrefixUnaryExpression(n))return [K.MinusToken,K.PlusToken].includes(n.operator)&&ts.isNumericLiteral(n.operand);
  if(ts.isArrowFunction(n)||ts.isFunctionExpression(n))return true;
  if(ts.isArrayLiteralExpression(n))return n.elements.every(e=>ts.isOmittedExpression(e)||literalAllocation(e));
  if(ts.isObjectLiteralExpression(n)){
    return n.properties.every(p=>ts.isPropertyAssignment(p)&&
      (ts.isIdentifier(p.name)||ts.isStringLiteral(p.name)||ts.isNumericLiteral(p.name))&&p.name.text!=='__proto__'&&literalAllocation(p.initializer));
  }
  return false;
}
function declarationOnlyClass(n){
  // Heritage reads the superclass/prototype at evaluation time. A computed
  // key, decorator or static initializer can call arbitrary code before any
  // consumer imports a name. Instance field expressions run only at new().
  if(n.heritageClauses?.length||ts.getDecorators(n)?.length)return false;
  return n.members.every(m=>
    !ts.isClassStaticBlockDeclaration(m)&&!ts.getDecorators(m)?.length&&
    (!m.name||!ts.isComputedPropertyName(m.name))&&
    !(m.modifiers?.some(v=>v.kind===K.StaticKeyword)&&m.initializer));
}

// A declaration resolver can point at a different file than the live ESM
// implementation. Only corroborated implementation paths prove eager effects.
export function runtimeResolution(sources,resolve,{tracked,packages,paths}){
  return (spec,path)=>{
    const chosen=resolve(spec,path);
    if(!chosen||!sources.has(chosen)||/[?#\\]/.test(spec))return;
    if(/^\.{1,2}\//.test(spec)){
      const original=posix.join(posix.dirname(path),spec);
      if(original===chosen)return chosen;
      if(tracked&&!tracked.has(original)&&original.endsWith('.js')&&original.slice(0,-3)+'.ts'===chosen)return chosen;
      return;
    }
    const match=/^(@[^/]+\/[^/]+|[^@./][^/]*)(?:\/(.+))?$/.exec(spec),pkg=match&&packages?.get(match[1]);
    if(!pkg)return;
    const key=match[2]?'./'+match[2]:'.',table=pkg.exports;
    const rootForm=typeof table==='string'||table&&typeof table==='object'&&!Array.isArray(table)&&Object.keys(table).every(n=>!n.startsWith('.'));
    let entry=key==='.'&&rootForm?table:table?.[key];
    if(!entry&&key.startsWith('./src/')&&table?.['./src/*']==='./src/*')entry=key;
    let runtime=entry,decl;
    if(entry&&typeof entry==='object'&&!Array.isArray(entry)){
      const branches=Object.entries(entry).filter(([k])=>k!=='types');
      if(!branches.some(([k])=>k==='import'||k==='default')||!branches.every(([,v])=>v===branches[0][1]))return;
      runtime=branches[0][1];decl=entry.types;
    }
    if(typeof runtime!=='string'||!runtime.startsWith('./')||runtime.split('/').includes('..'))return;
    if(runtime.startsWith('./src/')&&posix.join(pkg.root,runtime)===chosen)return chosen;
    if(!runtime.startsWith('./lib/types/')||!runtime.endsWith('.js')||decl!==runtime.slice(0,-3)+'.d.ts')return;
    const src=posix.join(pkg.root,'src',runtime.slice('./lib/types/'.length,-3)+'.ts');
    if(src===chosen&&paths?.[spec]?.length===1&&posix.normalize(paths[spec][0])===chosen)return chosen;
  };
}

function graphFor(sources,resolve){
  const modules=new Map(),verified=new Map();
  function inspect(path){
    if(modules.has(path))return modules.get(path);
    const bytes=need(sources.get(path));
    const source=bytes.toString('utf8'),tree=create(path,source);
    need(ts.isExternalModule(tree)&&!tree.parseDiagnostics.length&&!tree.isDeclarationFile);
    function jsx(n){return ts.isJsxElement(n)||ts.isJsxFragment(n)||ts.isJsxSelfClosingElement(n)||ts.forEachChild(n,x=>jsx(x)||undefined);}
    // JSX-preserve cannot account for a downstream JSX runtime auto-import.
    if(tree.languageVariant===ts.LanguageVariant.JSX)need(!jsx(tree));
    const js=rawJs(path,source),file=create(path+'.jsx',js,ts.ScriptKind.JSX);
    need(!file.parseDiagnostics.length);
    const deps=new Set(),requests=[],locals=new Map(),exports=new Map(),stars=[];
    function put(map,n,value){need(typeof n==='string'&&!map.has(n));map.set(n,value);}
    const local=(node,value)=>{need(ts.isIdentifier(node));put(locals,node.text,value);};
    function add(s,n){const entry={path,name:n.text,node:s};local(n,entry);if(exported(s))put(exports,defaulted(s)?'default':n.text,{local:n.text});}
    function dep(s){
      need(!s.attributes&&ts.isStringLiteralLike(s.moduleSpecifier));
      const dest=need(resolve(s.moduleSpecifier.text,path));need(sources.has(dest)&&!dest.endsWith('.d.ts')&&/\.[cm]?[jt]sx?$/.test(dest));
      deps.add(dest);return dest;
    }
    for(const s of file.statements){
      if(ts.isImportDeclaration(s)){
        const dest=dep(s),c=s.importClause;
        need(!c?.phaseModifier);
        const imported=(n,name)=>{local(n,{dest,name});requests.push({dest,name});};
        if(c?.name)imported(c.name,'default');
        const l=c?.namedBindings;
        if(l&&ts.isNamespaceImport(l))local(l.name,{dest,namespace:true});
        if(l&&ts.isNamedImports(l))for(const e of l.elements)imported(e.name,(e.propertyName??e.name).text);
      }else if(ts.isExportDeclaration(s)){
        const dest=s.moduleSpecifier?dep(s):undefined,l=s.exportClause;
        if(!l)stars.push(need(dest));
        else if(ts.isNamedExports(l))for(const e of l.elements){
          const name=(e.propertyName??e.name).text;
          put(exports,e.name.text,dest?{dest,name}:{local:name});if(dest)requests.push({dest,name});
        }else {need(dest);put(exports,l.name.text,{dest,namespace:true});}
      }else if(ts.isFunctionDeclaration(s)){
        need(s.body);if(s.name)add(s,s.name);else {need(defaulted(s));put(exports,'default',{path,name:'default',node:s});}
      }else if(ts.isClassDeclaration(s)){
        need(declarationOnlyClass(s));
        if(s.name)add(s,s.name);else {need(defaulted(s));put(exports,'default',{path,name:'default',node:s});}
      }else if(ts.isVariableStatement(s)){
        need((s.declarationList.flags&ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const);
        for(const d of s.declarationList.declarations){need(ts.isIdentifier(d.name)&&literalAllocation(d.initializer));add(s,d.name);}
      }else if(ts.isExportAssignment(s)){
        need(!s.isExportEquals&&literalAllocation(s.expression));put(exports,'default',{path,name:'default',node:s});
      }else if(!ts.isEmptyStatement(s)){
        need(ts.isExpressionStatement(s)&&ts.isStringLiteral(s.expression));
      }
    }
    const i={path,tree,file,deps,requests,locals,exports,stars};modules.set(path,i);return i;
  }
  // ResolveExport uses a per-request visited set. Re-entering a star cycle
  // yields no binding on that edge; ambiguous distinct identities are fatal.
  function binding(path,name,seen=new Set()){
    const k=path+'\0'+name;if(seen.has(k))return;
    const next=new Set(seen).add(k),i=inspect(path);
    let x=i.exports.get(name);
    if(x){
      if(x.local)x=need(i.locals.get(x.local));
      if(x.node)return x;
      if(x.namespace)return {path:x.dest,name:'*'};
      return binding(x.dest,x.name,next);
    }
    if(name==='default')return;
    let found;
    for(const p of i.stars){
      const b=binding(p,name,next);if(!b)continue;
      need(!found||found.path===b.path&&found.name===b.name);found=b;
    }
    return found;
  }
  function closure(path){
    if(verified.has(path))return verified.get(path);
    const paths=new Set([path]);
    for(const p of paths){const i=inspect(p);for(const d of i.deps)paths.add(d);}
    for(const p of paths){
      const i=inspect(p);
      for(const r of i.requests)need(binding(r.dest,r.name));
      for(const n of i.exports.keys())need(binding(p,n));
    }
    const result=[...paths].filter(p=>p!==path).sort();verified.set(path,result);return result;
  }
  return {inspect,closure,binding};
}

// Compare original lexical binding identities, including shorthand property
// reads. Rechecking only the small generated program lets an omitted original
// declaration disappear behind a same-named browser global (e.g. Map).
function closedSelections(info,declarations,imports){
  const {file}=info,path=file.fileName;
  const host={getSourceFile:p=>p===path?file:undefined,fileExists:p=>p===path,readFile:p=>p===path?file.text:undefined,
    getCurrentDirectory:()=>'',getDefaultLibFileName:()=>'',getDirectories:()=>[],writeFile:()=>{},getCanonicalFileName:p=>p,useCaseSensitiveFileNames:()=>true,getNewLine:()=>'\n'};
  const checker=ts.createProgram([path],{noLib:true,noResolve:true,allowJs:true,jsx:ts.JsxEmit.Preserve,target:ts.ScriptTarget.ESNext},host).getTypeChecker();
  const moduleSymbols=new Map();
  const remember=(n,name)=>{const symbol=checker.getSymbolAtLocation(n);need(symbol);moduleSymbols.set(symbol,name);};
  for(const s of file.statements){
    if(ts.isFunctionDeclaration(s)||ts.isClassDeclaration(s)){if(s.name)remember(s.name,s.name.text);}
    if(ts.isVariableStatement(s))for(const d of s.declarationList.declarations)remember(d.name,d.name.text);
    if(ts.isImportDeclaration(s)){
      const c=s.importClause;if(c?.name)remember(c.name,c.name.text);
      const l=c?.namedBindings;if(l&&ts.isNamespaceImport(l))remember(l.name,l.name.text);
      if(l&&ts.isNamedImports(l))for(const e of l.elements)remember(e.name,e.name.text);
    }
  }
  const seen=new Set();
  function visit(n){
    need(!ts.isMetaProperty(n)||n.keywordToken!==K.ImportKeyword);
    need(!ts.isCallExpression(n)||n.expression.kind!==K.ImportKeyword);
    if(ts.isIdentifier(n)){
      need(n.text!=='eval');
      const sym=ts.isShorthandPropertyAssignment(n.parent)&&n.parent.name===n?checker.getShorthandAssignmentValueSymbol(n.parent):checker.getSymbolAtLocation(n);
      const top=moduleSymbols.get(sym);if(top)need(declarations.has(top)||imports.has(top));
    }
    ts.forEachChild(n,visit);
  }
  for(const n of declarations){
    const original=info.locals.get(n);
    need(original?.node);
    if(!seen.has(original.node)){seen.add(original.node);visit(original.node);}
  }
}

function retainedEdges(file){
  const edges=[];
  function visit(n){
    if((ts.isImportDeclaration(n)||ts.isExportDeclaration(n))&&n.moduleSpecifier)edges.push({n,spec:n.moduleSpecifier.text});
    if(ts.isCallExpression(n)&&n.expression.kind===K.ImportKeyword&&n.arguments.length&&ts.isStringLiteralLike(n.arguments[0]))edges.push({n,spec:n.arguments[0].text});
    ts.forEachChild(n,visit);
  }
  visit(file);return edges;
}
function requestKey(n){
  const names=projectionRequestNames(n);if(!names)return;
  const elements=ts.isImportDeclaration(n)?n.importClause.namedBindings.elements:n.exportClause.elements;
  return JSON.stringify([n.kind,...elements.filter(e=>!e.isTypeOnly).map(e=>[(e.propertyName??e.name).text,e.name.text]).sort()]);
}
// A retained full consumer can already have imported a different copy of the
// declaration. Do not establish a new canonical identity in that case, even if
// a projected function or class prints identically in both generated files.
function conflictingConsumers(sources,owners,generated,resolve,projections){
  const rejected=new Set();
  for(const [path,target]of owners){
    const raw=sources.get(path);if(!raw)continue;
    const source=raw.toString('utf8'),mayRefer=ts.preProcessFile(source,true,true).importedFiles.some(r=>projections.has(resolve(r.fileName,path)));
    if(!mayRefer)continue;
    const options={target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext,jsx:ts.JsxEmit.Preserve};
    const tree=create(path+'.jsx',ts.transpileModule(source,{fileName:path,compilerOptions:options}).outputText,ts.ScriptKind.JSX);
    const original=retainedEdges(tree).map(e=>({...e,d:resolve(e.spec,path)})).filter(e=>projections.has(e.d));
    if(!original.length)continue;
    const rawTarget=generated.get(target),actual=rawTarget&&retainedEdges(create(target,rawTarget.toString('utf8')));
    for(const edge of original){
      const key=requestKey(edge.n),candidate=projections.get(edge.d),names=projectionRequestNames(edge.n);
      const same=actual?.filter(e=>requestKey(e.n)===key);
      if(!key||!names.every(n=>candidate.names.has(n))||!same?.length||!same.every(e=>fromPath(target,e.spec)===candidate.target))rejected.add(edge.d);
    }
  }
  return rejected;
}

// Validate a named dependency against the *emitted* full owner's export
// table. An unresolved external/star or conflicting star identity stays open.
function emittedExport(generated,path,name,active=new Set()){
  const key=path+'\0'+name;if(active.has(key))return;
  const raw=generated.get(path);if(!raw)throw unproven;
  const next=new Set(active).add(key),tree=create(path,raw.toString('utf8'));
  need(!tree.parseDiagnostics.length);
  const direct=[],stars=[],local=new Map();
  for(const s of tree.statements){
    if(ts.isFunctionDeclaration(s)||ts.isClassDeclaration(s)||ts.isVariableStatement(s)){
      if(s.modifiers?.some(m=>m.kind===K.DeclareKeyword))continue;
      const ns=ts.isVariableStatement(s)?s.declarationList.declarations.map(d=>d.name?.text):[s.name?.text];
      for(const n of ns)if(n){
        local.set(n,path+'\0'+n);if(exported(s)&&(defaulted(s)?'default':n)===name)direct.push({local:n});
      }
    }else if(ts.isImportDeclaration(s)&&!s.importClause?.isTypeOnly){
      const c=s.importClause,l=c?.namedBindings,dest=fromPath(path,s.moduleSpecifier.text);
      if(c?.name)local.set(c.name.text,{dest,name:'default'});
      if(l&&ts.isNamedImports(l))for(const e of l.elements)if(!e.isTypeOnly)local.set(e.name.text,{dest,name:(e.propertyName??e.name).text});
    }else if(ts.isExportDeclaration(s)&&!s.isTypeOnly){
      const spec=s.moduleSpecifier?.text,dest=spec&&fromPath(path,spec),l=s.exportClause;
      if(!l)stars.push(dest);
      else if(ts.isNamedExports(l))for(const e of l.elements)if(!e.isTypeOnly&&e.name.text===name){
        const original=(e.propertyName??e.name).text;direct.push(spec?{dest,name:original}:{local:original});
      }
    }
  }
  if(direct.length){
    need(direct.length===1);let r=direct[0];
    if(r.local)r=need(local.get(r.local));
    if(typeof r==='string')return r;
    return emittedExport(generated,need(r.dest),r.name,next);
  }
  if(name==='default')return;
  let match;
  for(const dep of stars){
    const origin=emittedExport(generated,need(dep),name,next);if(!origin)continue;
    need(!match||match===origin);match=origin;
  }
  return match;
}
export function browserProjectionOwners({sources,adapted,generated,owners=new Map(),resolve,tracked,packages,paths}){
  const liveResolve=runtimeResolution(sources,resolve,{tracked,packages,paths});
  const entries=[...adapted.values()].filter(r=>r.projection),graph=graphFor(sources,liveResolve),result=new Map(),edges=new Map();
  const uniquePaths=new Map(),uniqueTargets=new Map(),fullTargets=new Set(owners.values());
  for(const r of entries){
    uniquePaths.set(r.path,(uniquePaths.get(r.path)??0)+1);
    uniqueTargets.set(r.projection.target,(uniqueTargets.get(r.projection.target)??0)+1);
  }
  for(const r of entries){
    const p=r.projection,{path}=r,target=p.target;
    if(owners.has(path)||fullTargets.has(target)||uniquePaths.get(path)!==1||uniqueTargets.get(target)!==1||!sources.has(path)||!generated.has(target))continue;
    try{
      need(typeof target==='string'&&target.startsWith('app/src/')&&posix.normalize(target)===target&&target.endsWith('.js'));
      const bytes=Buffer.from(sources.get(path));
      if(r.gitBlob&&createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex')!==r.gitBlob)throw Error('stale browser projection source: '+path);
      const dependencies=graph.closure(path),info=graph.inspect(path);
      need(p.declarations.every(normalName)&&p.exports.every(normalName)&&new Set(p.exports).size===p.exports.length);
      const names=new Set(),selected=new Set(p.declarations),imported=new Set(),requirements=[];
      for(const n of p.exports){const b=graph.binding(path,n);if(b?.path===path&&b.name===n&&selected.has(n))names.add(n);}
      need(names.size);
      for(const [spec,uses]of Object.entries(p.imports??{})){
        const dest=need(liveResolve(spec,path)),to=fromPath(target,p.specifiers?.[spec]??spec);
        need(to&&generated.has(to)&&Array.isArray(uses)&&uses.every(normalName));
        for(const n of uses){const alias=info.locals.get(n);need(alias?.dest===dest&&alias.name===n);imported.add(n);}
        requirements.push({dest,target:to,names:uses});
      }
      closedSelections(info,selected,imported);
      // The adapter generator copies exact declarations and rejects unresolved
      // JS. A present target alone does not authenticate its current contents.
      need(browserDeclarations(info.tree,p)===generated.get(target).toString('utf8'));
      result.set(path,{target,names,dependencies});edges.set(path,requirements);
    }catch(e){if(e!==unproven)throw e;}
  }
  for(const p of conflictingConsumers(sources,owners,generated,resolve,result))result.delete(p);
  let changed;
  do{
    changed=false;
    for(const [p,req]of edges)if(result.has(p)&&req.some(e=>{
      if(owners.has(e.dest)){
        if(owners.get(e.dest)!==e.target)return true;
        try{return !e.names.every(n=>emittedExport(generated,e.target,n));}
        catch(error){if(error!==unproven)throw error;return true;}
      }
      const owner=result.get(e.dest);
      return owner?.target!==e.target||!e.names.every(n=>owner.names.has(n));
    })){result.delete(p);changed=true;}
  }while(changed);
  return result;
}

