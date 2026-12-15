import {createHash} from 'node:crypto';
import {posix} from 'node:path';
import ts from 'typescript';
import {binding,preloadChecker} from './electron-forwarding-shape.mjs';
import {augmentedOrigins} from './native-module-facades.mjs';
import {exactTsAlias} from './linked-scalar-build.mjs';
import {wireModuleId} from './wire-catalog.mjs';
import {rustString} from './contracts.mjs';
import {argType,guardBody,id,need,outsideByteGuard,rustType} from './native-byte-guard-body.mjs';
import {byteGuardSupport} from './native-byte-guard-support.mjs';
const K=ts.SyntaxKind;
const sha=(bytes,kind)=>createHash(kind).update(bytes).digest('hex');
const blob=bytes=>{const b=Buffer.from(bytes);return createHash('sha1').update('blob '+b.length+'\0').update(b).digest('hex');};
const readConfig=(path,b)=>{const r=ts.parseConfigFileTextToJson(path,b.toString());return !r.error&&r.config;};
const literalArray=t=>t&&ts.isTypeOperatorNode(t)&&t.operator===K.ReadonlyKeyword&&ts.isArrayTypeNode(t.type)&&t.type.elementType.kind===K.StringKeyword;
const simple=s=>typeof s==='string'&&/^[A-Za-z_][A-Za-z0-9_]*$/.test(s);
function surface(tree,ambient){
  const declarations=[];
  for(const st of tree.statements){
    if(!ambient&&ts.isImportDeclaration(st))continue;
    need(st.modifiers?.some(m=>m.kind===K.ExportKeyword)&&st.modifiers.every(m=>m.kind===K.ExportKeyword||ambient&&m.kind===K.DeclareKeyword));
    if(ts.isFunctionDeclaration(st)){
      need(id(st.name)&&!st.typeParameters&&!st.asteriskToken&&st.type?.kind===K.NumberKeyword);
      const params=st.parameters.map(p=>{need(id(p.name)&&p.type&&!p.questionToken&&!p.initializer&&!p.dotDotDotToken&&!p.modifiers);return {name:p.name.text,type:need(argType(p.type))};});
      declarations.push({kind:'function',name:st.name.text,params});
    }else if(ts.isClassDeclaration(st)){
      need(id(st.name)&&!st.typeParameters&&!st.members.length&&st.heritageClauses?.length===1);
      const h=st.heritageClauses[0];need(h.token===K.ExtendsKeyword&&h.types.length===1&&id(h.types[0].expression)&&h.types[0].expression.text==='Error'&&!h.types[0].typeArguments);
      declarations.push({kind:'error',name:st.name.text});
    }else{
      need(ts.isVariableStatement(st)&&(st.declarationList.flags&ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const);
      for(const d of st.declarationList.declarations){need(id(d.name)&&literalArray(d.type));declarations.push({kind:'array',name:d.name.text});}
    }
  }
  need(new Set(declarations.map(x=>x.name)).size===declarations.length);return declarations;
}
function rustArgs(f){return ['realm:&mut crate::error_classes::ErrorModuleBindings',...f.params.map(p=>'p_'+p.name+':'+rustType[p.type])].join(',');}

export function nativeByteGuards(sources,{candidates=sources,eligible=sources,tracked,buildInputs=new Map(),hostDeclarations=[],errorModules=[],initializerModules=[]}={}){
  const host=new Map(hostDeclarations.map(r=>[r.path,r])),errors=new Map(errorModules.map(r=>[r.path,r])),initializers=new Map(initializerModules.map(r=>[r.path,r]));
  const files=new Map(),file=p=>{if(!files.has(p))files.set(p,ts.createSourceFile(p,sources.get(p).toString(),99,true));return files.get(p);};
  const chosen=new Map(),modules=new Map(),outputs=new Map(),active=new Set(),seen=new Set();
  for(const p of candidates.keys()){
    if(!eligible.has(p)||!sources.has(p)||!host.has(p))continue;
    const b=sources.get(p);if(!b.includes('Uint8Array')||!b.includes('number')||!b.includes('throw')||
       (!b.includes('Buffer.from(')&&(!b.includes(' extends Error')||!b.includes('catch'))))continue;
    const t=file(p);if(t.statements.length<=18&&t.statements.every(s=>ts.isImportDeclaration(s)||ts.isClassDeclaration(s)||ts.isFunctionDeclaration(s)||ts.isVariableStatement(s)))chosen.set(p,t);
  }
  const checker=preloadChecker(chosen),pkgByName=new Map(),baseRaw=buildInputs.get('tsconfig.base.json'),base=baseRaw&&readConfig('tsconfig.base.json',baseRaw);
  const verify=(p,b)=>{need(b!==undefined);if(tracked&&tracked.get(p)?.blob!==blob(b))throw Error('Changed byte-guard proof '+p);};
  for(const [p,b]of buildInputs)if(p.endsWith('/package.json')){
    const pkg=JSON.parse(b.toString());if(!pkg.name||!pkg.exports)continue;
    pkgByName.set(pkg.name,pkgByName.has(pkg.name)?null:{root:posix.dirname(p),path:p,pkg});
  }
  const packages=new Map([...pkgByName].filter(([,v])=>v).map(([name,v])=>[name,{root:v.root,exports:v.pkg.exports}]));
  const augmented=augmentedOrigins(sources,packages,file);
  const artifact=p=>{
    const h=need(host.get(p));need(sources.has(p)&&blob(sources.get(p))===h.sourceBlob&&typeof h.declaration==='string');
    const c=buildInputs.get(h.project);need(c&&blob(c)===h.configBlob&&base&&base.compilerOptions?.target?.toLowerCase()==='es2024'&&
      base.compilerOptions.module?.toLowerCase()==='esnext'&&base.compilerOptions.moduleResolution?.toLowerCase()==='bundler'&&
      base.compilerOptions.strict===true&&base.compilerOptions.declaration===true&&base.compilerOptions.rewriteRelativeImportExtensions===true&&
      base.compilerOptions.allowImportingTsExtensions===true&&base.compilerOptions.verbatimModuleSyntax===false&&!base.compilerOptions.noEmit&&
      !base.compilerOptions.emitDeclarationOnly&&!base.compilerOptions.plugins?.length&&!base.extends);
    const root=posix.dirname(h.project),settings=readConfig(h.project,c);
    need(settings&&posix.join(root,settings.extends)==='tsconfig.base.json'&&settings.compilerOptions?.rootDir==='src'&&settings.compilerOptions.outDir==='lib/types'&&
      Object.keys(settings.compilerOptions).every(k=>['rootDir','outDir','tsBuildInfoFile'].includes(k))&&p.startsWith(root+'/src/'));
    const emitted=root+'/lib/types/'+p.slice((root+'/src/').length).replace(/\.ts$/,'.d.ts');need(h.emittedPaths?.length===1&&h.emittedPaths[0]===emitted);
    verify(p,sources.get(p));verify(h.project,c);verify('tsconfig.base.json',baseRaw);
    return {project:h.project,configBlob:h.configBlob,sourceBlob:h.sourceBlob,declarationHash:sha(h.declaration,'sha256'),emitted};
  };
  function edge(p,spec){
    if(/^\.\.?\/[\w./-]+\.ts$/.test(spec)){const path=posix.join(posix.dirname(p),spec);need(host.get(path)?.project===host.get(p)?.project);return {path,specifier:spec,inputs:[]};}
    const name=spec.startsWith('@')?spec.split('/').slice(0,2).join('/'):spec.split('/')[0],pkg=need(pkgByName.get(name));
    const key='.'+spec.slice(name.length),ex=need(pkg.pkg.exports[key]);need(pkg.pkg.type==='module'&&typeof ex==='object'&&!Array.isArray(ex)&&typeof ex.types==='string'&&
      /^\.\/lib\/types\/[\w/-]+\.d\.ts$/.test(ex.types)&&ex.default===ex.types.replace(/\.d\.ts$/,'.js')&&Object.entries(ex).every(([k,v])=>k==='types'||v===ex.default));
    const files=pkg.pkg.files;need(Array.isArray(files)&&files.every(v=>typeof v==='string'&&!v.startsWith('!'))&&
      files.some(v=>v===ex.default.slice(2)||['lib','lib/types','lib/types/**/*.js'].includes(v)));
    const path=pkg.root+'/src/'+ex.types.slice('./lib/types/'.length).replace(/\.d\.ts$/,'.ts');
    need(exactTsAlias(base?.compilerOptions?.paths?.[spec],path,tracked??sources)&&artifact(path).emitted===posix.join(pkg.root,ex.types));
    verify(pkg.path,buildInputs.get(pkg.path));return {path,specifier:spec,inputs:[pkg.path]};
  }
  function compile(path){
    if(outputs.has(path))return outputs.get(path);need(chosen.has(path)&&!active.has(path)&&!seen.has(path)&&!augmented.has(path));active.add(path);seen.add(path);
    try{
      const tree=chosen.get(path);need(!tree.parseDiagnostics.length);
      const proof=artifact(path),dts=ts.createSourceFile(path+'.d.ts',host.get(path).declaration,99,true);
      const exports=surface(tree,false);need(!dts.parseDiagnostics.length&&JSON.stringify(exports)===JSON.stringify(surface(dts,true)));
      need(exports.some(e=>e.kind==='function'));const functions=[],arrays=new Map(),classes=new Map(),imports=new Map(),dependencies=[],rust=['#![allow(non_snake_case,unused_parens,unused_variables)]'];
      for(const st of tree.statements){
        if(ts.isImportDeclaration(st)){
          const c=st.importClause;need(!st.attributes&&c&&!c.name&&!c.isTypeOnly&&c.namedBindings&&ts.isNamedImports(c.namedBindings)&&c.namedBindings.elements.length);
          const e=edge(path,st.moduleSpecifier.text),dep=compile(e.path);dependencies.push(e);
          for(const i of c.namedBindings.elements){const target=need(dep.functions.find(f=>f.name===(i.propertyName??i.name).text));need(!i.isTypeOnly);
            imports.set(i,{...target,path:e.path,rust:'super::'+wireModuleId(e.path)+'::f_'+target.name});}
        }else if(ts.isClassDeclaration(st)){
          const owner=need(errors.get(path)),name=st.name.text;need(owner.gitBlob===proof.sourceBlob&&simple(owner.module)&&
            owner.classes.some(c=>c.name===name&&c.base==='Error'&&c.implicit&&!c.parents?.length)&&!binding(st.heritageClauses[0].types[0].expression,checker));
          classes.set(st,'C_'+name);rust.push('pub use crate::error_classes::'+owner.module+'::{C_'+name+',T_'+name+','+name+'};');
        }else if(ts.isVariableStatement(st)){
          for(const d of st.declarationList.declarations){
            const owner=need(initializers.get(path)),name=d.name.text,i=need(owner.items.find(i=>i.exported&&i.name===name&&i.symbol==='init_'+name));
            need(owner.gitBlob===proof.sourceBlob&&simple(owner.module)&&d.initializer&&ts.isArrayLiteralExpression(d.initializer)&&d.initializer.elements.every(ts.isStringLiteralLike)&&
              i.start===d.initializer.getStart(tree)&&i.end===d.initializer.end);arrays.set(d,{t:'array',r:'C_'+name});
            rust.push('pub fn C_'+name+'(realm:&mut crate::error_classes::ErrorModuleBindings)->crate::data_values::Value { realm.literal('+rustString(path)+','+
              rustString(name)+',crate::literal_initializers::'+owner.module+'::init_'+name+') }');
          }
        }
      }
      for(const st of tree.statements.filter(ts.isFunctionDeclaration)){
        const f=guardBody(tree,st,checker,imports,arrays,classes),{code,...body}=f;functions.push(body);
        rust.push('pub fn f_'+f.name+'('+rustArgs(f)+')->Result<f64,crate::error_classes::NativeError> {',...code,'}');
      }
      need(functions.some(f=>f.operations.includes('uint-le')||f.operations.includes('import-call')));
      const row={whole:true,rust:rust.join('\n')+'\n',exports,functions,dependencies,hostDeclaration:proof,consumers:[]};outputs.set(path,row);return row;
    }finally{active.delete(path);}
  }
  for(const p of chosen.keys())try{compile(p);}catch(e){if(e!==outsideByteGuard)throw e;}
  const readerFiles=new Map(),readerEdges=new Map();
  for(const p of eligible.keys()){
    if(!host.has(p)||!sources.has(p))continue;const b=sources.get(p);
    if(![...outputs.values()].some(r=>r.functions.some(f=>b.includes(f.name))))continue;
    const t=file(p);const found=[];
    for(const st of t.statements.filter(ts.isImportDeclaration)){
      const c=st.importClause; if(c?.isTypeOnly||!c?.namedBindings||!ts.isNamedImports(c.namedBindings)||st.attributes)continue;
      if(!c.namedBindings.elements.some(e=>[...outputs.values()].some(r=>r.functions.some(f=>f.name===(e.propertyName??e.name).text))))continue;
      try{const e=edge(p,st.moduleSpecifier.text);if(outputs.has(e.path)){artifact(p);found.push([st,e]);}}catch(e){if(e!==outsideByteGuard)throw e;}
    }
    if(found.length){readerFiles.set(p,t);readerEdges.set(p,found);}
  }
  // A call witness must survive the project's TS-to-ESM emit. Use the JS binder to
  // exclude erased expressions, same-spelling property keys and shadowed imports.
  const emitted=new Map();
  for(const [p,t] of readerFiles){
    const js=ts.transpileModule(t.text,{fileName:p,compilerOptions:{target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,rewriteRelativeImportExtensions:true,
      allowImportingTsExtensions:true,verbatimModuleSyntax:false},reportDiagnostics:true});
    need(!js.diagnostics?.some(d=>d.category===ts.DiagnosticCategory.Error));const fileName=p.replace(/\.ts$/,'.js');
    emitted.set(fileName,ts.createSourceFile(fileName,js.outputText,99,true,ts.ScriptKind.JS));
  }
  const rc=preloadChecker(emitted);
  for(const [p,found]of readerEdges){
    const t=emitted.get(p.replace(/\.ts$/,'.js')),links=new Map();
    for(const [original,e]of found){
      const spec=e.specifier.startsWith('.')?e.specifier.replace(/\.ts$/,'.js'):e.specifier;
      const sourceBindings=new Map(original.importClause.namedBindings.elements.filter(b=>!b.isTypeOnly).map(b=>[b.name.text,(b.propertyName??b.name).text]));
      for(const s of t.statements.filter(ts.isImportDeclaration)){
        const names=s.importClause?.namedBindings;if(s.moduleSpecifier.text!==spec||!names||!ts.isNamedImports(names))continue;
        for(const b of names.elements){const n=(b.propertyName??b.name).text;if(sourceBindings.get(b.name.text)!==n)continue;
          const f=outputs.get(e.path).functions.find(x=>x.name===n);if(f)links.set(b,{f,e});}
      }
    }
    function visit(n){
      const hit=ts.isCallExpression(n)&&id(n.expression)&&links.get(binding(n.expression,rc));
      if(hit&&!n.questionDotToken&&n.arguments.length===hit.f.params.length&&!n.arguments.some(ts.isSpreadElement)){
        outputs.get(hit.e.path).consumers.push({owner:p,export:hit.f.name,local:n.expression.text,start:n.getStart(t),end:n.end,arity:n.arguments.length,edge:hit.e,hostDeclaration:artifact(p)});
      }
      ts.forEachChild(n,visit);
    }visit(t);
  }
  const publishable=new Map();
  function ready(p){
    if(!publishable.has(p)){const row=outputs.get(p);
      const ok=row.functions.every(f=>row.consumers.some(c=>c.export===f.name))&&row.dependencies.every(e=>ready(e.path));
      publishable.set(p,ok);}
    return publishable.get(p);
  }
  const inputs=new Set();
  for(const [p,row] of outputs){
    if(!ready(p))continue;
    for(const [i,c]of row.consumers.entries()){
      const f=row.functions.find(f=>f.name===c.export);c.symbol='call_'+i+'_'+c.start;
      row.rust+='pub fn '+c.symbol+'('+rustArgs(f)+')->Result<f64,crate::error_classes::NativeError> { f_'+f.name+'(realm,'+f.params.map(p=>'p_'+p.name).join(',')+') }\n';
    }
    for(const file of [p,'tsconfig.base.json',row.hostDeclaration.project,...row.dependencies.flatMap(e=>e.inputs),...row.consumers.flatMap(c=>[c.owner,c.hostDeclaration.project,...c.edge.inputs])])inputs.add(file);
    modules.set(p,row);
  }
  return {modules,inputs:[...inputs].sort(),support:byteGuardSupport,coverage:{candidates:chosen.size,whole:modules.size,functions:[...modules.values()].reduce((a,v)=>a+v.functions.length,0),
    calls:[...modules.values()].reduce((a,v)=>a+v.consumers.length,0)}};
}
