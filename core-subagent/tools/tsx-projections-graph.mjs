import ts from 'typescript';
import {parse} from 'svelte/compiler';
import {projectRenderParts} from './tsx-projections-render-parts.mjs';
import {localePropType} from './tsx-projections-locale-types.mjs';
import {slotCapabilities} from './tsx-projections-slots.mjs';
import {posix} from 'node:path';
import {retainedPropShape,tsxProjections} from './tsx-projections.mjs';

const unknown=Symbol('unresolved export');
const has=(node,kind)=>node.modifiers?.some(m=>m.kind===kind);
const named=node=>ts.isFunctionDeclaration(node)||ts.isClassDeclaration(node)||ts.isEnumDeclaration(node);
const key=(path,name)=>path+'\0'+name;
const componentPath=p=>typeof p==='string'&&p.startsWith('app/src/')&&posix.normalize(p)===p&&p.endsWith('.svelte');

// Resolve the pinned ESM export, not a plausible filename. Explicit exports
// shadow stars, stars never forward default, and a diamond is unambiguous only
// if both edges end at exactly the same original declaration.
function sourceExports(sources,resolvePath){
  const tables=new Map(),answers=new Map();
  function table(path){
    if(tables.has(path))return tables.get(path);
    if(!path||!sources.has(path))return;
    const tree=ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true);
    if(tree.parseDiagnostics.length)return;
    const exports=new Map(),locals=new Map(),stars=[],dependencies=[],forwards=[],functions=new Map();
    const add=(m,n,v)=>m.set(n,m.has(n)?unknown:v);
    let barrel=true;
    for(const st of tree.statements){
      if(ts.isInterfaceDeclaration(st)||ts.isTypeAliasDeclaration(st)||ts.isEmptyStatement(st))continue;
      if(ts.isImportDeclaration(st)){
        if(st.importClause?.isTypeOnly)continue;
        const owner=st.attributes?undefined:resolvePath(path,st.moduleSpecifier.text),cl=st.importClause;
        if(cl?.name)add(locals,cl.name.text,{owner,name:'default'});
        const b=cl?.namedBindings;
        if(b&&ts.isNamedImports(b))for(const e of b.elements)if(!e.isTypeOnly)add(locals,e.name.text,{owner,name:(e.propertyName??e.name).text});
        if(b&&ts.isNamespaceImport(b))add(locals,b.name.text,unknown);
        // Import-then-export aliases can be followed by name. Elision and
        // side-effect ordering of such a barrel need their own initializer.
        barrel=false;continue;
      }
      if(ts.isExportDeclaration(st)){
        if(st.isTypeOnly)continue;
        const owner=st.moduleSpecifier&&!st.attributes?resolvePath(path,st.moduleSpecifier.text):undefined;
        if(!st.exportClause){stars.push(owner);dependencies.push(owner);continue;}
        if(ts.isNamedExports(st.exportClause)){
          const entries=st.exportClause.elements.filter(e=>!e.isTypeOnly);
          for(const e of entries)add(exports,e.name.text,st.moduleSpecifier?{owner,name:(e.propertyName??e.name).text}:{local:(e.propertyName??e.name).text});
          if(st.moduleSpecifier)for(const e of entries)forwards.push([owner,(e.propertyName??e.name).text]);
          if(st.moduleSpecifier&&(entries.length||!st.exportClause.elements.length))dependencies.push(owner);
          continue;
        }
        add(exports,st.exportClause.name.text,unknown);barrel=false;continue;
      }
      barrel=false;
      if(ts.isExportAssignment(st)){
        add(exports,'default',!st.isExportEquals&&ts.isIdentifier(st.expression)?{local:st.expression.text}:unknown);
      }else if(named(st)){
        const name=st.name?.text??'default',id=key(path,name);
        if(st.name)add(locals,name,{id});
        if(ts.isFunctionDeclaration(st))functions.set(name,st);
        if(has(st,ts.SyntaxKind.ExportKeyword))add(exports,has(st,ts.SyntaxKind.DefaultKeyword)?'default':name,{id});
      }else if(ts.isVariableStatement(st)){
        function declare(n){
          if(!ts.isIdentifier(n)){for(const b of n.elements)if(ts.isBindingElement(b))declare(b.name);return;}
          add(locals,n.text,{id:key(path,n.text)});
          if(has(st,ts.SyntaxKind.ExportKeyword))add(exports,n.text,{local:n.text});
        }
        for(const d of st.declarationList.declarations){
          declare(d.name);if(ts.isIdentifier(d.name)&&d.initializer&&ts.isArrowFunction(d.initializer))functions.set(d.name.text,d.initializer);
        }
      }else if(st.name&&has(st,ts.SyntaxKind.ExportKeyword))add(exports,st.name.text,unknown);
    }
    const value={tree,exports,locals,stars,barrel,dependencies,forwards,functions};tables.set(path,value);return value;
  }
  function lookup(path,name,pending){
    if(!path)return unknown;
    const id=key(path,name);
    if(pending.has(id))return unknown;
    const t=table(path);if(!t)return unknown;
    const active=new Set(pending).add(id);
    function follow(item){
      if(!item||item===unknown)return unknown;
      if(item.id)return item.id;
      if(item.local)return follow(t.locals.get(item.local));
      return lookup(item.owner,item.name,active);
    }
    if(t.exports.has(name))return follow(t.exports.get(name));
    if(name==='default')return;
    const matches=new Set(t.stars.map(p=>lookup(p,name,active)).filter(v=>v!==undefined));
    return matches.size>1?unknown:matches.values().next().value;
  }
  function binding(path,name){const id=key(path,name);if(!answers.has(id))answers.set(id,lookup(path,name,new Set()));return answers.get(id);}
  return {table,binding};
}

// Only explicit public props will be passed to independently ported adapters.
// An anchor renderer additionally needs the two-argument Svelte snippet and
// the matching React cloneElement(children, { ref, ... }) contract.
function targetContract(target,bytes,source,fn){
  if(!componentPath(target)||!bytes||!fn)return;
  const ast=parse(bytes.toString(),{filename:target,modern:true});
  const inputs=ast.instance?.content.body.flatMap(st=>st.declarations??[]).filter(d=>
    d.init?.type==='CallExpression'&&d.init.callee.name==='$props')??[];
  if(inputs.length>1)return;
  const pattern=inputs[0]?.id;
  if(pattern&&pattern.type!=='ObjectPattern')return;
  const props=pattern?.properties.filter(p=>p.type==='Property'&&!p.computed).map(p=>p.key.name??p.key.value)??[];
  const contract={target,props,primitiveProps:[]};
  const children=pattern?.properties.find(p=>p.type==='Property'&&p.key.name==='children')?.value;
  if(!children)return contract;
  const originalParam=fn.parameters[0]?.name;
  const originalChild=originalParam&&ts.isObjectBindingPattern(originalParam)&&originalParam.elements.find(b=>(b.propertyName??b.name).text==='children')?.name;
  if(ts.isIdentifier(originalChild??source)&&children.type==='Identifier'){
    const direct=[];
    function nativeUses(node){
      if(ts.isIdentifier(node)&&node.text===originalChild.text&&node!==originalChild){
        const wrap=node.parent;
        if(ts.isJsxExpression(wrap)&&wrap.expression===node&&ts.isJsxElement(wrap.parent)){
          const tag=wrap.parent.openingElement.tagName;
          let html=true;
          for(let p=wrap.parent;p&&p!==fn;p=p.parent){
            if(ts.isJsxElement(p)&&['svg','math'].includes(p.openingElement.tagName.getText(source)))html=false;
          }
          direct.push(html&&ts.isIdentifier(tag)?tag.text:null);
        }else direct.push(null);
      }
      ts.forEachChild(node,nativeUses);
    }
    nativeUses(fn.body);
    const snippets=new Set();
    for(const s of ast.fragment.nodes.filter(n=>n.type==='SnippetBlock')){
      const arg=s.parameters?.[0],branch=s.body?.nodes?.[0],check=branch?.test,first=branch?.consequent?.nodes;
      if(s.parameters?.length===1&&arg.type==='Identifier'&&branch?.type==='IfBlock'&&check?.type==='BinaryExpression'&&check.operator==='==='&&
        check.left?.operator==='typeof'&&check.left.argument?.name===arg.name&&check.right?.value==='function'&&first?.length===1&&
        first[0].type==='RenderTag'&&first[0].expression?.callee?.name===arg.name&&!first[0].expression.arguments.length)snippets.add(s.expression.name);
    }
    const seats=[];
    function findSeat(nodes,parent){
      for(const n of nodes){
        if(n.type==='RegularElement'&&!['svg','math'].includes(n.name))findSeat(n.fragment.nodes,n.name);
        else if(n.type==='RenderTag'&&snippets.has(n.expression?.callee?.name)&&n.expression.arguments.length===1&&
          n.expression.arguments[0]?.type==='Identifier'&&n.expression.arguments[0].name===children.name)seats.push(parent);
      }
    }
    findSeat(ast.fragment.nodes,null);
    if(direct.length===1&&seats.length===1&&direct[0]===seats[0]&&['span','button','div','label','section','p'].includes(seats[0]))
      contract.childrenNamespace='html';
  }
  const cloneImports=[];
  for(const st of source.statements)if(ts.isImportDeclaration(st)&&st.moduleSpecifier.text==='react')
    for(const n of st.importClause?.namedBindings?.elements??[])if((n.propertyName??n.name).text==='cloneElement')cloneImports.push(n.name);
  const renders=[];
  function visit(node){
    if(!node||typeof node!=='object')return;
    if(node.type==='RenderTag'&&node.expression?.callee?.name===children.name)renders.push(node.expression);
    for(const [key,v] of Object.entries(node))if(key!=='metadata'&&key!=='loc')visit(v);
  }
  visit(ast.fragment);
  if(renders.length!==1||renders[0].arguments.length!==2||!cloneImports.length)return contract;
  const args=renders[0].arguments;
  function returnsObject(arg,keys){
    const f=ast.instance.content.body.find(s=>arg.type==='Identifier'&&s.type==='FunctionDeclaration'&&s.id.name===arg.name);
    return f?.params.length===1&&f.body.body.some(s=>s.type==='ReturnStatement'&&s.argument?.type==='ObjectExpression'&&
      keys.every(key=>s.argument.properties.some(p=>!p.computed&&(p.key?.name??p.key?.value)===key)));
  }
  if(!returnsObject(args[0],['destroy'])||!returnsObject(args[1],['aria-describedby','onclick','onfocus','onpointerenter']))return contract;
  const patternNode=fn.parameters[0]?.name;
  const child=patternNode&&ts.isObjectBindingPattern(patternNode)&&patternNode.elements.find(e=>(e.propertyName??e.name).text==='children')?.name;
  if(!child)return contract;
  const opts={noResolve:true,noLib:true,types:[]},host=ts.createCompilerHost(opts);
  host.getSourceFile=p=>p===source.fileName?source:undefined;
  const checker=ts.createProgram([source.fileName],opts,host).getTypeChecker();
  const symbol=n=>checker.getSymbolAtLocation(n),imports=new Set(cloneImports.map(symbol)),binding=symbol(child);
  if(!binding||imports.has(undefined))return contract;
  function cloned(n){
    if(ts.isFunctionLike(n))return false;
    if(ts.isCallExpression(n)&&ts.isIdentifier(n.expression)&&imports.has(symbol(n.expression))&&
      n.arguments.length>=2&&ts.isIdentifier(n.arguments[0])&&symbol(n.arguments[0])===binding&&ts.isObjectLiteralExpression(n.arguments[1])&&
      ['ref','aria-describedby','onPointerEnter','onFocus','onClick'].every(name=>n.arguments[1].properties.some(p=>p.name?.text===name)))return true;
    return ts.forEachChild(n,cloned);
  }
  if(cloned(fn.body))contract.anchor=true;
  return contract;
}

// A property declared scalar cannot carry a React element, render callback or
// ref object. Imported simple interfaces are common for visual primitives.
// Rich/generic types remain opaque; a caller may still pass a proven scalar.
function scalarProps(param,path,table,resolvePath){
  const result=new Set(),primitive=new Set([ts.SyntaxKind.StringKeyword,ts.SyntaxKind.NumberKeyword,
    ts.SyntaxKind.BooleanKeyword,ts.SyntaxKind.BigIntKeyword,ts.SyntaxKind.UndefinedKeyword,ts.SyntaxKind.NullKeyword]);
  function declaration(p,name,seen){
    if(!p||seen.has(key(p,name)))return;
    const t=table(p);if(!t)return;
    const next=new Set(seen).add(key(p,name));
    const ds=t.tree.statements.filter(s=>(ts.isInterfaceDeclaration(s)||ts.isTypeAliasDeclaration(s))&&s.name.text===name);
    if(ds.length===1&&!ds[0].typeParameters)return {p,d:ds[0],seen:next};
    for(const s of t.tree.statements)if(ts.isImportDeclaration(s)){
      const e=s.importClause?.namedBindings?.elements?.find(b=>b.name.text===name);
      if(e){const owner=resolvePath(p,s.moduleSpecifier.text),id=(e.propertyName??e.name).text;
        const target=table(owner)?.tree.statements.find(n=>n.name?.text===id&&has(n,ts.SyntaxKind.ExportKeyword));
        if(target)return declaration(owner,id,next);
      }
    }
  }
  function visit(t,p,seen,fields){
    if(!t)return false;
    if(ts.isParenthesizedTypeNode(t))return visit(t.type,p,seen,fields);
    if(ts.isTypeReferenceNode(t)&&ts.isIdentifier(t.typeName)&&!t.typeArguments){
      const ref=declaration(p,t.typeName.text,seen);
      if(ref)return visit(ts.isTypeAliasDeclaration(ref.d)?ref.d.type:ref.d,ref.p,ref.seen,fields);
    }
    if(fields){
      if(ts.isIntersectionTypeNode(t)){for(const k of t.types)visit(k,p,seen,true);}
      if(ts.isTypeLiteralNode(t)||ts.isInterfaceDeclaration(t))for(const m of t.members){
        if(ts.isPropertySignature(m)&&m.name.text&&visit(m.type,p,seen,false))result.add(m.name.text);
      }
      return false;
    }
    if(ts.isUnionTypeNode(t))return t.types.every(k=>visit(k,p,seen,false));
    return primitive.has(t.kind)||ts.isLiteralTypeNode(t)&&(ts.isLiteralExpression(t.literal)||
      [ts.SyntaxKind.NullKeyword,ts.SyntaxKind.TrueKeyword,ts.SyntaxKind.FalseKeyword].includes(t.literal.kind));
  }
  visit(param?.type,path,new Set(),true);return [...result];
}

// A converter-certified whole entry may initialize a dependency. Check the
// runtime export set after TypeScript erasure and its current generated links;
// a partial barrel with the requested name is not sufficient.
function moduleSurface(path,bytes){
  if(!/\.[cm]?[jt]sx?$/.test(path)||/\.d\.[cm]?ts$/.test(path))return;
  const code=ts.transpileModule(bytes.toString(),{fileName:path,compilerOptions:{
    target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext,jsx:ts.JsxEmit.Preserve}}).outputText;
  const tree=ts.createSourceFile(path,code,ts.ScriptTarget.Latest,true,ts.ScriptKind.JSX);
  if(tree.parseDiagnostics.length)return;
  const names=[],deps=[];
  for(const s of tree.statements){
    if(ts.isImportDeclaration(s)||ts.isExportDeclaration(s)){
      if(s.attributes)return;
      if(s.moduleSpecifier)deps.push(s.moduleSpecifier.text);
      if(ts.isExportDeclaration(s)){
        if(!s.exportClause||!ts.isNamedExports(s.exportClause))return;
        for(const e of s.exportClause.elements)names.push(e.name.text);
      }
    }else if(ts.isExportAssignment(s))names.push('default');
    else if(has(s,ts.SyntaxKind.ExportKeyword)){
      if(has(s,ts.SyntaxKind.DefaultKeyword))names.push('default');
      else if(named(s)&&s.name)names.push(s.name.text);
      else if(ts.isVariableStatement(s)){
        for(const d of s.declarationList.declarations){if(!ts.isIdentifier(d.name))return;names.push(d.name.text);}
      }else return;
    }
  }
  return {names:names.sort(),deps};
}

export function projectViewGraph(pending,{sources,output,owners=[],knownViews=new Map(),resolvePath,optionsFor=()=>({}),staticComponents=new Map(),
  passiveComponents=new Set(),completeModules=new Map(),retainedTypes=new Map(),supplementalViews,slotOutlets,renderParts=false,packages=new Map(),localeTypes=new Map(),projectedSlotTypes=new Map()}){
  const {table,binding}=sourceExports(sources,resolvePath),views=new Map(),facades=new Map();
  for(const [path,target] of completeModules){
    if(typeof target!=='string'||!target.startsWith('app/src/')||posix.normalize(target)!==target||!/\.[cm]?[jt]s$/.test(target))continue;
    const bytes=output.get(target);
    if(!sources.has(path)||!bytes)continue;
    const original=moduleSurface(path,sources.get(path)),converted=moduleSurface(target,bytes);
    if(!original||!converted||JSON.stringify(original.names)!==JSON.stringify(converted.names))continue;
    if(converted.deps.some(dep=>!dep.startsWith('.')||!output.get(posix.join(posix.dirname(target),dep))))continue;
    facades.set(path,target);
  }
  const typeOwners=new Map();
  function typeOwner(parent,spec,name){
    const path=resolvePath(parent,spec),target=retainedTypes.get(path);
    if(localeTypes.has(path)){
      const id=key(path,name);
      if(!typeOwners.has(id))typeOwners.set(id,localePropType(path,name,{sources,output,localeTypes,resolvePath}));
      return typeOwners.get(id);
    }
    if(!target||!target.startsWith('app/src/')||posix.normalize(target)!==target||!target.endsWith('.ts'))return;
    const id=key(path,name);
    if(!typeOwners.has(id)){
      const bytes=sources.get(path),current=output.get(target);
      const shape=bytes&&current&&bytes.toString()===current.toString()&&retainedPropShape(path,bytes,name);
      typeOwners.set(id,shape?{...shape,target,bytes}:undefined);
    }
    return typeOwners.get(id);
  }
  // A conflict is sticky, independent of source iteration order.
  function register(id,view){
    if(typeof id!=='string')return;
    const prior=views.get(id);
    if(prior===unknown||prior&&prior.target!==view.target){views.set(id,unknown);return;}
    if(!prior||view.props||view.childrenNamespace)views.set(id,view);
  }
  const lookupTypes=new Map();
  const partTrees=renderParts?new Map():undefined;
  const slotEvidence=slotCapabilities(pending,{partTrees,sources,resolvePath,slotOutlets,staticComponents,packages,projectedSlotTypes,lookupTypes});
  const rows=new Map(owners.map(row=>[row.path,row]));
  const contracts=new Map();
  function describe(id,target){
    if(typeof id!=='string'||!componentPath(target))return;
    const cache=key(id,target);if(contracts.has(cache))return contracts.get(cache);
    const [path,name]=id.split('\0');
    const t=table(path),fn=t?.functions.get(name);
    if(!fn?.body||fn.parameters.length>1||fn.asteriskToken||has(fn,ts.SyntaxKind.AsyncKeyword))return;
    const contract=targetContract(target,output.get(target)??staticComponents.get(target),t.tree,fn);
    if(contract){
      contract.primitiveProps=scalarProps(fn.parameters[0],path,table,resolvePath);
      const param=fn.parameters[0]?.name;
      const sourceProps=param&&ts.isObjectBindingPattern(param)?param.elements.filter(e=>!e.dotDotDotToken).map(e=>(e.propertyName??e.name).text):contract.primitiveProps;
      contract.props=contract.props.filter(p=>sourceProps.includes(p));
    }
    contracts.set(cache,contract);return contract;
  }
  for(const [path,names] of knownViews)for(const [name,target] of names){
    if(!componentPath(target))continue;
    const id=binding(path,name);register(id,describe(id,target)??{target});
  }
  function adapter(id,target){
    if(typeof id!=='string'||!rows.get(id.split('\0')[0])?.targets.includes(target))return;
    const contract=describe(id,target);
    if(contract)register(id,contract);
  }
  for(const row of owners){
    // An explicit generated facade proves the correspondence of both export
    // names. A multi-module adapter listing a screen as a shared target is
    // insufficient to establish that identity.
    for(const file of row.targets){
      if(!/\.[cm]?[jt]s$/.test(file)||file.endsWith('.d.ts'))continue;
      const raw=output.get(file)?.toString();
      if(!raw?.includes('.svelte')||!raw.includes('export'))continue;
      const js=ts.createSourceFile(file,raw,ts.ScriptTarget.Latest,true);
      for(const ex of js.statements){
        if(!ts.isExportDeclaration(ex)||ex.isTypeOnly||!ts.isStringLiteralLike(ex.moduleSpecifier??ex)||
            !ex.exportClause||!ts.isNamedExports(ex.exportClause)||!ex.moduleSpecifier.text.startsWith('.'))continue;
        const target=posix.join(posix.dirname(file),ex.moduleSpecifier.text);
        if(!componentPath(target))continue;
        for(const e of ex.exportClause.elements){
          if(!e.isTypeOnly&&(e.propertyName??e.name).text==='default')adapter(binding(row.path,e.name.text),target);
        }
      }
    }
    for(const target of row.targets)if(staticComponents.has(target)){
      const name=posix.basename(target,'.svelte'),id=binding(row.path,name);
      if(id===key(row.path,name))adapter(id,target);
    }
  }
  const alternatives=new Map(),attempted=new Set();
  function independentOwner(id){
    if(!supplementalViews||typeof id!=='string')return;
    const path=id.split('\0')[0],row=rows.get(path);
    if(!path.endsWith('.tsx')||pending.has(path)||attempted.has(path)||row?.coverage!=='full'||
      row.track!=='ui'||!row.targets.some(t=>t.endsWith('.js'))||
      !row.targets.every(t=>(t.endsWith('.js')||t.endsWith('.d.ts'))&&output.has(t)))return;
    attempted.add(path);
    const bytes=sources.get(path),surface=bytes&&moduleSurface(path,bytes);
    // A second representation cannot duplicate any external initializer or
    // exported store. Accept only independent, fully reproduced component modules.
    if(!surface||surface.deps.length||!surface.names.length)return;
    const result=tsxProjections(path,bytes,{...optionsFor(path),resolveType:typeOwner});
    const published=result.components.filter(c=>c.public).map(c=>c.name).sort();
    if(!result.whole||JSON.stringify(published)!==JSON.stringify(surface.names))return;
    const facade=[...result.output.keys()].find(f=>f.endsWith('/index.js'));
    alternatives.set(path,result);facades.set(path,facade);
    for(const name of published)register(binding(path,name),result.contracts.get(name));
  }
  function component(path,spec,name){
    const owner=resolvePath(path,spec),id=binding(owner,name);
    if(!views.has(id))independentOwner(id);
    const v=views.get(id);
    if(v===unknown||!v)return;
    // Preserve an already verified direct binding; newly traversed aliases
    // additionally require an inspectable target-prop contract.
    if(knownViews.get(owner)?.get(name)===v.target)return v.anchor?v:{target:v.target,...(passiveComponents.has(v.target)&&{passive:true}),...(v.childrenNamespace&&{childrenNamespace:v.childrenNamespace})};
    return v.props?(passiveComponents.has(v.target)?{...v,passive:true}:v):undefined;
  }
  function initialization(path,active=new Set()){
    if(!path||active.has(path))return;
    if(facades.has(path))return [facades.get(path)];
    const t=table(path);if(!t?.barrel)return;
    if(t.forwards.some(([owner,name])=>typeof binding(owner,name)!=='string'))return;
    const next=new Set(active).add(path),order=new Set();
    for(const dep of t.dependencies){const parts=initialization(dep,next);if(!parts)return;for(const p of parts)order.add(p);}
    return [...order];
  }
  function initializers(path,spec,st){
    const owner=resolvePath(path,spec),cl=st.importClause,b=cl?.namedBindings;
    if(b&&!ts.isNamedImports(b))return;
    const names=[...(cl?.name?['default']:[]),...(b?.elements??[]).map(e=>(e.propertyName??e.name).text)];
    if(names.some(n=>typeof binding(owner,n)!=='string'))return;
    return initialization(owner);
  }
  const results=new Map(),watches=new Map();
  let frontier=[...pending.keys()];
  while(frontier.length){
    for(const path of frontier){
      const watch=[];
      function observe(fn,args){const value=fn(...args);watch.push({fn,args,was:JSON.stringify(value)});return value;}
      const r=tsxProjections(path,pending.get(path),{...optionsFor(path),resolveType:typeOwner,lookupTypes:lookupTypes.get(path),slotEvidence:slotEvidence.get(path),
        resolveComponent:(...args)=>observe(component,args),resolveInitialization:(...args)=>observe(initializers,args)});
      results.set(path,r);watches.set(path,watch);
    }
    for(const path of frontier){
      const r=results.get(path);
      const exports=table(path)?.exports??new Map();
      for(const [name,contract] of r.contracts??[]){
        const id=key(path,name);
        if([...exports.keys()].some(n=>binding(path,n)===id))register(id,contract);
      }
      if(r.whole)facades.set(path,[...r.output.keys()].find(p=>p.endsWith('/index.js')));
    }
    frontier=[...watches].filter(([,seen])=>seen.some(({fn,args,was})=>JSON.stringify(fn(...args))!==was)).map(([p])=>p);
  }
  if(partTrees)for(const [path,source] of partTrees){
    const result=results.get(path);
    const parts=projectRenderParts(path,source,result,{project:tsxProjections,options:optionsFor(path),resolveComponent:component});
    result.renderParts=parts.map(({code,...part})=>{
      if(result.output.has(part.target))throw Error('Conflicting JSX part '+part.target);
      result.output.set(part.target,code);
      return part;
    });
  }
  if(alternatives.size){
    const needed=new Set();
    for(const r of results.values()){
      for(const c of r.components)for(const target of c.links)needed.add(target);
      for(const [path,raw] of r.output)if(path.endsWith('/index.js')){
        const js=ts.createSourceFile(path,raw,ts.ScriptTarget.Latest);
        for(const s of js.statements)if(ts.isImportDeclaration(s)&&s.moduleSpecifier.text.startsWith('.'))
          needed.add(posix.join(posix.dirname(path),s.moduleSpecifier.text));
      }
    }
    for(const [path,r] of alternatives)if([...r.output.keys()].some(t=>needed.has(t)))supplementalViews.set(path,r);
  }
  return results;
}
