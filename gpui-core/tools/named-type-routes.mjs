import ts from 'typescript';
import {createHash} from 'node:crypto';
import {posix} from 'node:path';
import {moduleSpecifier} from './client-modules.mjs';

const prefix='/original-type-surface/';
const filename=p=>prefix+p+'.d.ts';
const sourcePath=file=>file.fileName.startsWith(prefix)?file.fileName.slice(prefix.length,-5):undefined;
function relative(parent,owner){
  const p=posix.relative(posix.dirname(parent),owner);
  return p.startsWith('.')?p:'./'+p;
}
const exported=n=>n.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword);

// Build symbol identity from the pinned project declaration emit, before any
// adaptation of React render returns or rewriting of module specifiers.
export function namedTypeRoutes({sources,originalProjects,resolve,anchors=new Map(),matchExternal}){
  if(!originalProjects?.size)return ()=>undefined;
  const files=new Map();
  for(const [path,r] of originalProjects){
    const raw=r.sourceDeclaration??r.declaration;
    if(raw&&sources.has(path))files.set(path,raw);
  }
  for(const [p,raw] of sources)if(p.endsWith('.d.ts')&&!files.has(p))files.set(p,raw.toString());
  // Consumers sometimes load the provider's built .d.ts instead of a
  // project-reference redirect. Match the producer's real emit location AND
  // its contents: similarly named packages or stale artifacts cannot alias.
  const published=new Map();
  for(const [path,project] of originalProjects){
    if(!files.has(path)||!project.emittedPaths?.length)continue;
    const digest=createHash('sha256').update(files.get(path)).digest('hex');
    for(const dest of project.emittedPaths){
      const owner=published.get(dest);
      published.set(dest,!published.has(dest)||owner?.path===path?{path,digest}:null);
    }
  }
  function resolved(spec,path){
    const selected=resolve(spec,path),proof=originalProjects.get(path)?.externalScopes?.[spec];
    if(proof?.internal&&proof.internal!==selected){
      const owner=published.get(proof.internal);
      if(!owner||owner.path!==selected||owner.digest!==proof.declarationHash)return;
    }
    return selected;
  }
  const options={module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ES2022,moduleResolution:ts.ModuleResolutionKind.Bundler,
    noLib:true,types:[],skipLibCheck:true};
  const host=ts.createCompilerHost(options);
  const cache=new Map();
  function tree(path){
    if(files.has(path)&&!cache.has(path))cache.set(path,ts.createSourceFile(filename(path),files.get(path),options.target,true));
    return cache.get(path);
  }
  host.getSourceFile=file=>file.startsWith(prefix)?tree(file.slice(prefix.length,-5)):undefined;
  host.resolveModuleNames=(names,file)=>names.map(spec=>{
    const p=resolved(spec,file.slice(prefix.length,-5));
    if(files.has(p))return {resolvedFileName:filename(p),extension:ts.Extension.Dts};
  });
  const program=ts.createProgram([...files.keys()].map(filename),options,host),checker=program.getTypeChecker();
  const exports=new Map(),closures=new Map(),infos=new Map(),symbols=new Map(),external=new Map();
  const terminal=s=>s&&checker.getMergedSymbol(s.flags&ts.SymbolFlags.Alias?checker.getAliasedSymbol(s):s);
  function members(path){
    if(!exports.has(path)){
      const symbol=tree(path)?.symbol;
      exports.set(path,new Map(symbol?checker.getExportsOfModule(symbol).map(s=>[s.name,terminal(s)]):[]));
    }
    return exports.get(path);
  }
  // TypeScript's export table can select the first contributor even when two
  // star exports are ambiguous. Follow the declaration's actual export edges
  // until its public name is explicit, checking aliases in the original graph.
  const proven=new Map();
  function uniqueExport(path,name,active=new Set()){
    const k=JSON.stringify([path,name]);
    if(proven.has(k))return proven.get(k);
    if(active.has(k))return;
    const file=tree(path),declared=members(path).get(name);
    if(!file||!declared)return;
    const next=new Set(active).add(k),stars=[];
    let explicit=false,valid=true;
    function follow(spec,otherName){
      const target=resolved(spec,path);
      return target&&uniqueExport(target,otherName,next)===declared;
    }
    for(const st of file.statements){
      if(exported(st)&&st.name?.text===name||name==='default'&&st.modifiers?.some(m=>m.kind===ts.SyntaxKind.DefaultKeyword))explicit=true;
      if(!ts.isExportDeclaration(st))continue;
      if(!st.exportClause){if(st.moduleSpecifier&&name!=='default')stars.push(st.moduleSpecifier.text);continue;}
      if(!ts.isNamedExports(st.exportClause))continue;
      for(const e of st.exportClause.elements){
        if(e.name.text!==name)continue;
        explicit=true;
        if(st.moduleSpecifier){valid&&=follow(st.moduleSpecifier.text,(e.propertyName??e.name).text);continue;}
        const s=checker.getExportSpecifierLocalTargetSymbol(e);
        if(terminal(s)!==declared){valid=false;continue;}
        for(const d of s?.declarations??[]){
          if(ts.isImportSpecifier(d))valid&&=follow(d.parent.parent.parent.moduleSpecifier.text,(d.propertyName??d.name).text);
          else if(ts.isImportClause(d))valid&&=follow(d.parent.moduleSpecifier.text,'default');
        }
      }
    }
    if(!explicit){
      let present=false;
      for(const spec of stars){
        const origin=resolved(spec,path);
        if(!origin||!tree(origin)){valid=false;break;}
        if(members(origin).has(name)){
          present=true;
          if(!follow(spec,name)){valid=false;break;}
        }
      }
      valid&&=present;
    }
    if(valid)proven.set(k,declared);
    return valid?declared:undefined;
  }
  function direct(origin,name){
    const k=JSON.stringify([origin,name]);if(symbols.has(k))return symbols.get(k);
    const sym=uniqueExport(origin,name);
    let result;
    if(sym?.flags&ts.SymbolFlags.Type){
      // A declaration with contributor modules still has exactly one actual
      // top-level declaration owner. Ambient member declarations are not roots.
      const owners=new Set(sym.declarations?.filter(d=>ts.isSourceFile(d.parent)&&exported(d)).map(d=>sourcePath(d.getSourceFile())));
      if(owners.size===1){
        const owner=[...owners][0];
        if(owner&&owner!==origin){
          const names=[...members(owner)].filter(([,v])=>v===sym).map(([n])=>n);
          const chosen=names.includes(sym.name)?sym.name:names.length===1?names[0]:undefined;
          if(chosen&&ts.isIdentifierText(chosen,ts.ScriptTarget.ES2022))result={owner,name:chosen,symbol:sym};
        }
      }
    }
    symbols.set(k,result);return result;
  }
  // Module exports may expose unrelated bindings without contributing ambient
  // scope. Unknown inputs are opaque: a redirect must still retain their scope.
  function info(path){
    if(infos.has(path))return infos.get(path);
    const deps=new Set(),effects=new Set(),file=tree(path);
    if(!file||file.parseDiagnostics.length||!ts.isExternalModule(file)||
      file.referencedFiles.length||file.typeReferenceDirectives.length||file.libReferenceDirectives.length){
      effects.add('file:'+path);
    }else{
      function collect(spec){
        const dep=resolved(spec,path);
        if(dep){deps.add(dep);return;}
        const proof=originalProjects.get(path)?.externalScopes?.[spec];
        if(!proof||proof.internal)effects.add('opaque:'+JSON.stringify([path,spec]));
        else if(proof.effects.length){
          const key='typing:'+JSON.stringify([spec,proof.graph]);
          external.set(key,{spec,proof});effects.add(key);
        }
      }
      function visit(n){
        if(ts.isModuleDeclaration(n)&&(ts.isStringLiteral(n.name)||n.flags&ts.NodeFlags.GlobalAugmentation)||
           ts.isNamespaceExportDeclaration(n)||ts.isImportEqualsDeclaration(n))effects.add('file:'+path);
        const literal=moduleSpecifier(n);
        if(literal&&ts.isStringLiteralLike(literal))collect(literal.text);
        ts.forEachChild(n,visit);
      }
      visit(file);
      for(const spec of originalProjects.get(path)?.emptyScopeImports??[])collect(spec);
    }
    const result={effects,deps};infos.set(path,result);return result;
  }
  function closure(path){
    if(closures.has(path))return closures.get(path);
    const deps=new Set([path]),effects=new Set();
    for(const p of deps){
      const row=info(p);
      for(const d of row.deps)deps.add(d);
      for(const effect of row.effects)effects.add(effect);
    }
    const result={deps,effects};closures.set(path,result);return result;
  }
  function scopeWitness(origin,owners,target){
    const before=closure(origin),available=new Set();
    function add(p){for(const effect of closure(p).effects)available.add(effect);}
    for(const p of owners)add(p);
    const directives=new Set();
    for(const key of before.effects){
      if(!external.has(key))continue;
      const {spec,proof}=external.get(key);
      const directive=target&&matchExternal?.(spec,proof,target);
      if(!directive)return;
      directives.add(directive);available.add(key);
    }
    const needed=[...before.effects].filter(k=>!available.has(k));
    const witnesses=new Set();
    for(const effect of needed){
      if(available.has(effect))continue;
      let owner;
      if(effect.startsWith('file:'))owner=effect.slice(5);
      else{
        const candidates=[...before.deps].filter(p=>p!==origin&&info(p).effects.has(effect));
        candidates.sort((a,b)=>Number(anchors.has(b))-Number(anchors.has(a))||
            closure(a).deps.size-closure(b).deps.size||(a<b?-1:a>b?1:0));
        owner=candidates[0];
      }
      if(!owner||owner===origin||!files.has(owner))return;
      witnesses.add(owner);add(owner);
    }
    return {witnesses,directives};
  }
  return function rewrite(path,declaration,target){
    if(!files.has(path))return;
    const file=ts.createSourceFile(filename(path),declaration,options.target,true);
    if(!ts.isExternalModule(file)||file.parseDiagnostics.length)return;
    const edits=[],routes=[],scopeOwners=new Set(),typeDirectives=new Set();
    for(const st of file.statements){
      const isImport=ts.isImportDeclaration(st);
      if(!isImport&&!ts.isExportDeclaration(st)||st.attributes||!ts.isStringLiteral(st.moduleSpecifier??st))continue;
      const clause=st.importClause,list=isImport?clause?.namedBindings:st.exportClause;
      if(!list||clause?.name||!(ts.isNamedImports(list)||ts.isNamedExports(list)))continue;
      const spec=st.moduleSpecifier.text,origin=resolved(spec,path);
      if(!origin||!files.has(origin))continue;
      if(!list.elements.length){
        if(!(clause?.isTypeOnly||st.isTypeOnly))continue;
        const scope=scopeWitness(origin,[],target);
        if(!scope||scope.witnesses.has(path)||[...scope.witnesses].some(w=>resolve(relative(path,w),path)!==w))continue;
        for(const w of scope.witnesses)scopeOwners.add(w);
        for(const t of scope.directives)typeDirectives.add(t);
        routes.push({specifier:spec,bindings:[],scope:[...scope.witnesses].sort(),...(scope.directives.size&&{types:[...scope.directives].sort()})});
        edits.push([st.getStart(file),st.end,'export {};']);
        continue;
      }
      const mapped=[];
      for(const n of list.elements){
        if(!ts.isIdentifier(n.name)||n.propertyName&&!ts.isIdentifier(n.propertyName))break;
        const name=(n.propertyName??n.name).text,found=direct(origin,name);
        if(!found||found.owner===path||!n.isTypeOnly&&!clause?.isTypeOnly&&!st.isTypeOnly&&(found.symbol.flags&ts.SymbolFlags.Value))break;
        mapped.push({source:name,local:n.name.text,owner:found.owner,name:found.name});
      }
      if(!mapped.length||mapped.length!==list.elements.length)continue;
      const byOwner=Map.groupBy(mapped,r=>r.owner),scope=scopeWitness(origin,byOwner.keys(),target);
      if(!scope||scope.witnesses.has(path))continue;
      const witness=scope.witnesses;
      const lines=[];
      for(const [owner,names] of byOwner){
        const target=relative(path,owner);
        if(resolve(target,path)!==owner)break;
        const bindings=names.map(r=>r.local===r.name?r.name:r.name+' as '+r.local);
        lines.push((isImport?'import':'export')+' type { '+bindings.join(', ')+' } from '+JSON.stringify(target)+';');
      }
      if(lines.length!==byOwner.size||[...witness].some(w=>resolve(relative(path,w),path)!==w))continue;
      for(const w of witness)scopeOwners.add(w);
      for(const type of scope.directives)typeDirectives.add(type);
      routes.push({specifier:spec,bindings:mapped,scope:[...witness].sort(),...(scope.directives.size&&{types:[...scope.directives].sort()})});
      edits.push([st.getStart(file),st.end,lines.join('\n')]);
    }
    if(!edits.length)return;
    for(const [a,b,text] of edits.reverse())declaration=declaration.slice(0,a)+text+declaration.slice(b);
    declaration=[...scopeOwners].sort().map(p=>'import type {} from '+JSON.stringify(relative(path,p))+';\n').join('')+declaration;
    declaration=[...typeDirectives].sort().map(n=>'/// <reference types="'+n+'" preserve="true" />\n').join('')+declaration;
    return {declaration,routes};
  };
}
