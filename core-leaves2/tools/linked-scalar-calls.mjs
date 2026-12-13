import ts from 'typescript';
import {lowerScalarFunction,unsupportedScalarBody} from './scalar-functions.mjs';
import {rustPattern} from './scalar-regex.mjs';
import {wireModuleId} from './wire-catalog.mjs';
import {linkedOwners} from './linked-scalar-owners.mjs';
import {lowerLinkedVectors} from './linked-scalar-vectors.mjs';
import {closedRecordBody,linkedProjectionSupport} from './linked-scalar-records.mjs';
import {isPredicateCallback,predicateCallbackImports} from './linked-predicate-callbacks.mjs';
import {propertyReaderInput} from './native-property-readers.mjs';
import {linkArrayCallers} from './linked-array-consumers.mjs';
import {preloadChecker} from './electron-forwarding-shape.mjs';
import {lowerLinkedConsumers} from './linked-scalar-consumers.mjs';

const S=ts.SyntaxKind;
const primitive = n=>({[S.StringKeyword]:'string',[S.BooleanKeyword]:'boolean',[S.NumberKeyword]:'number'})[n?.kind];
const scalarRust = {string:'Vec<u16>',boolean:'bool',number:'f64'};
const inputRust = {...scalarRust,string:'&[u16]'};
const plain = n=>typeof n==='string'&&/^[A-Za-z_][A-Za-z0-9_]*$/.test(n);
const need = v=>{if(!v)throw unsupportedScalarBody;return v;};
export const linkedScalarSupport=()=>[
  '#[derive(Clone, Debug, PartialEq)]',
  'pub enum LinkedPrimitive { Text(Vec<u16>), Number(f64), Boolean(bool) }',
  '#[derive(Clone, Debug, PartialEq)]',
  "pub enum LinkedValue { Text(Vec<u16>), Number(f64), Boolean(bool), Null, Array(Vec<Self>), Object(Vec<(&'static str, Self)>) }",linkedProjectionSupport,'',
].join('\n');

function arrayResult(t,globals) {
  if(t&&ts.isTypeOperatorNode(t)&&t.operator===S.ReadonlyKeyword)t=t.type;
  if(!t)return;
  const value=ts.isArrayTypeNode(t)?t.elementType:ts.isTypeReferenceNode(t)&&ts.isIdentifier(t.typeName)&&
    !globals.has(t.typeName.text)&&['Array','ReadonlyArray'].includes(t.typeName.text)&&t.typeArguments?.length===1?t.typeArguments[0]:undefined;
  if(!value)return;
  const types=[...new Set((ts.isUnionTypeNode(value)?value.types:[value]).map(primitive))];
  if(!types.every(Boolean))return;
  const mixed=types.length>1;
  return {type:'array['+types.join('|')+']',rust:'Vec<'+(mixed?'super::LinkedPrimitive':scalarRust[types[0]])+'>',
    expression(node,lower,own){
      need(ts.isArrayLiteralExpression(node));
      return 'vec!['+node.elements.map(n=>{
        const v=lower(n);need(types.includes(v.type));
        const variant={string:'Text',number:'Number',boolean:'Boolean'}[v.type];
        return mixed?'super::LinkedPrimitive::'+variant+'('+own(v)+')':own(v);
      }).join(', ')+']';
    }};
}

function rustWrapper(local,owner) {
  const args=owner.params.map((type,i)=>{
    const raw='a'+i, wrapped=type==='string'?'crate::wire::WireText('+raw+'.to_vec())':raw;
    return owner.brandFactory?wrapped:owner.brandArgs?.[i]?'&'+owner.brandArgs[i]+'::new('+wrapped+')':raw;
  });
  let call=owner.rust+'('+args.join(', ')+')';
  if(owner.brandFactory)call+='.into_inner()'+(owner.type==='string'?'.0':'');
  if(owner.borrowed)call+='.to_vec()';
  return 'fn f_'+local+'('+owner.params.map((p,i)=>'a'+i+': '+inputRust[p]).join(', ')+') -> '+scalarRust[owner.type]+' { '+call+' }';
}

// Bind one file without resolving other programs. Alias symbol identity is local;
// module resolution is exclusively the pinned graph, including ambiguous stars.
function references(graph,path,i,counts){
  const direct=i.imports.map(alias=>[alias,alias.namespace?null:graph.resolve(alias.dest,alias.name)]).filter(([a,o])=>
    i.locals.get(a.local)===a && (a.namespace?a.dest:o&&o!==graph.unknown));
  const found=new Map(),owners=new Map(),usedNames=new Set(),undefinedReads=new Set(),namespaceBindings=new Set();
  const locals=[];
  const localBodies=propertyReaderInput(path)&&!path.startsWith('packages/boot/')&&!graph.ready.has(path);
  if(localBodies){
    for(const [name,binding] of i.locals){
      const owner=graph.localOwner(path,name);
      if(owner)locals.push({node:binding.decl.name,owner});
    }
  }
  if(i.closedRecords===undefined){
    i.closedRecords=[];
    i.predicateCallbacks=[];
    if(localBodies){
      function visit(node){
        if(isPredicateCallback(node))i.predicateCallbacks.push(node);
        // Top-level declarations and methods have their own product registries.
        if((ts.isArrowFunction(node)||ts.isFunctionExpression(node))&&closedRecordBody(node)&&
          !i.nodes.some(candidate=>candidate.node===node))i.closedRecords.push(node);
        ts.forEachChild(node,visit);
      }
      visit(i.file);
    }
  }
  if(!direct.length&&!locals.length&&!i.closedRecords.length&&!i.predicateCallbacks.length)return {found,owners,undefinedReads};
  const host={getSourceFile:n=>n===path?i.file:undefined,getDefaultLibFileName:()=>'',writeFile:()=>{},getCurrentDirectory:()=>'',
    getDirectories:()=>[],fileExists:n=>n===path,readFile:n=>n===path?i.file.text:undefined,getCanonicalFileName:n=>n,
    useCaseSensitiveFileNames:()=>true,getNewLine:()=>'\n'};
  const program=ts.createProgram([path],{noLib:true,noResolve:true,target:ts.ScriptTarget.ESNext},host);
  const checker=program.getTypeChecker(), aliases=new Map();
  for(const [a,o]of direct){const symbol=checker.getSymbolAtLocation(a.node);if(symbol)aliases.set(symbol,{a,o});}
  const lexical=new Map();
  for(const {node,owner} of locals){
    const symbol=checker.getSymbolAtLocation(node);
    if(symbol?.declarations?.length===1)lexical.set(symbol,{node,owner});
  }
  let serial=0;
  const names=new Set();
  function namesIn(n){if(ts.isIdentifier(n))names.add(n.text);ts.forEachChild(n,namesIn);}
  namesIn(i.file);
  function bind(node,owner,buildSpecifiers){
    const key=owner.path+'\0'+owner.name;
    if(!usedNames.has(key)){
      let name;do{name='linked_import_'+serial++;}while(names.has(name));
      usedNames.add(key);owners.set(key,{name,owner});
    }
    found.set(node,{...owners.get(key),buildSpecifiers});
  }
  function runtime(node,inBody=false){
    if(ts.isTypeNode(node)||ts.isImportDeclaration(node)||ts.isExportDeclaration(node)||ts.isImportEqualsDeclaration(node))return;
    if(ts.isIdentifier(node)){
      const symbol=ts.isShorthandPropertyAssignment(node.parent)&&node.parent.name===node?checker.getShorthandAssignmentValueSymbol(node.parent):checker.getSymbolAtLocation(node);
      if(node.text==='undefined'&&symbol&&checker.isUndefinedSymbol(symbol))undefinedReads.add(node);
      const local=lexical.get(symbol);
      if(inBody&&local&&node!==local.node){
        bind(node,local.owner,[]);
        counts.localBindingSites++;
      }
      const r=aliases.get(symbol);
      if(r){
        let expression=node,owner=r.o;
        if(r.a.namespace){
          const p=node.parent;
          if(ts.isPropertyAccessExpression(p)&&p.expression===node&&!p.questionDotToken){expression=p;owner=graph.resolve(r.a.dest,p.name.text);}
          else if(ts.isElementAccessExpression(p)&&p.expression===node&&!p.questionDotToken&&ts.isStringLiteral(p.argumentExpression)){expression=p;owner=graph.resolve(r.a.dest,p.argumentExpression.text);}
          else return;
          if(owner&&owner!==graph.unknown)namespaceBindings.add(r.a);
        }
        if(owner&&owner!==graph.unknown){
          const n=r.a.namespace?ts.isPropertyAccessExpression(expression)?expression.name.text:expression.argumentExpression.text:r.a.name;
          bind(expression,owner,graph.evidence(r.a.dest,n,r.a.spec));
          let use=expression;
          while(ts.isParenthesizedExpression(use.parent)||ts.isNonNullExpression(use.parent)||ts.isAsExpression(use.parent)||ts.isSatisfiesExpression(use.parent))use=use.parent;
          const p=use.parent;
          if(owner.kind==='constant')counts.constantReadSites++;
          else if(ts.isCallExpression(p)&&p.expression===use)counts.functionCallSites++;
          else counts.functionValueSites++;
        }
      }
    }
    ts.forEachChild(node,child=>runtime(child,inBody||ts.isFunctionLike(node)&&child===node.body));
  }
  runtime(i.file);
  counts.resolvedImportBindings+=direct.filter(([a])=>!a.namespace).length+namespaceBindings.size;
  if(found.size)counts.usingModules++;
  return {found,owners,undefinedReads,checker};
}

function transform(node,refs) {
  const change=ts.transform(node,[ctx=>{
    const visit=n=>{
      if(ts.isShorthandPropertyAssignment(n)&&refs.has(n.name))
        return ts.factory.createPropertyAssignment(n.name,ts.factory.createIdentifier(refs.get(n.name).name));
      return refs.has(n)?ts.factory.createIdentifier(refs.get(n).name):ts.visitEachChild(n,visit,ctx);
    };
    return visit;
  }]);
  const result=change.transformed[0];change.dispose();return result;
}

function tryFunction(candidate,refs,info,synthetic=false,aggregate) {
  if(!plain(candidate.name)||!synthetic&&info.locals.get(candidate.name)===undefined)return;
  const via=new Map();
  function used(node){
    const link=refs.found.get(node);
    if(!link){ts.forEachChild(node,used);return;}
    const set=via.get(link.name)??new Set();for(const spec of link.buildSpecifiers)set.add(spec);
    via.set(link.name,set);
  }
  used(candidate.node.body);if(!via.size)return;
  const constants=new Map(),functions=new Map(),patterns=new Map();
  for(const {name,owner} of refs.owners.values()){
    if(owner.kind==='function')functions.set(name,{type:owner.type,params:owner.params.map(type=>({type}))});
    else constants.set(name,{type:owner.type,borrowed:owner.type==='string'&&!owner.owned,code:owner.code??owner.rust,constant:true,stable:true});
  }
  try{
    const node=transform(candidate.node,refs.found);
    let lowered;
    try{lowered=lowerScalarFunction({...candidate,node},constants,functions,info.moduleNames,new Map(),patterns,aggregate??arrayResult(node.type,info.moduleNames));}
    catch(e){
      if(e!==unsupportedScalarBody)throw e;
      lowered=lowerLinkedVectors({...candidate,node},constants,functions,info.moduleNames,patterns);
    }
    const keys=new Set([...lowered.calls,...lowered.constants]);
    const linked=[...refs.owners.values()].filter(o=>keys.has(o.name)).map(o=>({...o,buildSpecifiers:[...(via.get(o.name)??[])]}));
    if(!linked.length)return;
    return {lowered,linked,patterns};
  }catch(e){if(e!==unsupportedScalarBody)throw e;}
}

// A source-located anonymous projection is callable for the entire JS value
// domain via its observed typeof discriminator. None encodes every non-string;
// the sole admitted branch always returns undefined for those inputs.
function stringGuard(node,refs,info,id){
  if(!ts.isArrowFunction(node)||node.modifiers||node.typeParameters||node.type||node.parameters.length!==1)return;
  const p=node.parameters[0],b=node.body;
  if(!ts.isIdentifier(p.name)||p.initializer||p.dotDotDotToken||p.questionToken||p.modifiers||
    p.type&&p.type.kind!==S.UnknownKeyword||!ts.isConditionalExpression(b))return;
  const same=n=>ts.isIdentifier(n)&&n.text===p.name.text;
  const c=b.condition;
  if(!ts.isBinaryExpression(c)||c.operatorToken.kind!==S.AmpersandAmpersandToken||!ts.isBinaryExpression(c.left)||
    c.left.operatorToken.kind!==S.EqualsEqualsEqualsToken||!ts.isTypeOfExpression(c.left.left)||!same(c.left.left.expression)||
    !ts.isStringLiteral(c.left.right)||c.left.right.text!=='string'||!same(b.whenTrue)||
    !ts.isIdentifier(b.whenFalse)||b.whenFalse.text!=='undefined'||p.name.text==='undefined'||
    !ts.isCallExpression(c.right)||c.right.questionDotToken||c.right.typeArguments||c.right.arguments.length!==1||!same(c.right.arguments[0]))return;
  // An enclosing parameter/block can shadow the JS undefined value.
  // Prove this in the same lexical checker used to locate the matched import.
  if(!refs.undefinedReads.has(b.whenFalse))return;
  const link=refs.found.get(c.right.expression);
  if(link?.owner.kind!=='function'||link.owner.params.join(',')!=='string'||link.owner.type!=='boolean')return;
  return {lowered:{name:id,params:[{name:p.name.text,type:'typeof:string'}],type:'string|undefined',exported:false,
    code:'pub(crate) fn f_'+id+'(text: Option<&[u16]>) -> Option<Vec<u16>> { text.filter(|v| f_'+link.name+'(v)).map(<[u16]>::to_vec) }',calls:[link.name],constants:[],patterns:[]},
    linked:[link],patterns:new Map()};
}

function whole(info,selected,graph){
  if(info.deps.some(p=>!p||!graph.ready.has(p)))return false;
  if(info.imports.some(a=>!a.namespace&&(!graph.resolve(a.dest,a.name)||graph.resolve(a.dest,a.name)===graph.unknown)))return false;
  return info.file.statements.every(s=>{
    if(ts.isImportDeclaration(s))return !s.attributes;
    if(ts.isFunctionDeclaration(s))return !!s.name&&selected.has(s.name.text);
    if(ts.isInterfaceDeclaration(s)||ts.isTypeAliasDeclaration(s))return !s.modifiers?.length;
    if(ts.isVariableStatement(s))return (s.declarationList.flags&ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const&&
      !s.modifiers?.some(m=>m.kind!==S.ExportKeyword)&&s.declarationList.declarations.every(d=>ts.isIdentifier(d.name)&&
      d.initializer&&ts.isArrowFunction(d.initializer)&&selected.has(d.name.text));
    return false;
  });
}

export function linkedScalarCalls(sources,registries,options={}){
  const graph=linkedOwners(sources,registries,options), modules=new Map();
  const counts=()=>({sourceModules:0,resolvedImportBindings:0,localBindingSites:0,functionCallSites:0,constantReadSites:0,functionValueSites:0,usingModules:0});
  let coverage;
  // New public primitive bodies may themselves become callable imported owners.
  // Each iteration adds owners. No output can be justified by a cycle alone.
  let changed;
  do{
    changed=false;coverage=counts();
    for(const path of (options.eligible??sources).keys()){
      if(!sources.has(path)||!(/\.tsx?$/.test(path))||path.endsWith('.d.ts'))continue;
      const info=graph.info(path);coverage.sourceModules++;
      if(info.file.parseDiagnostics.length||!ts.isExternalModule(info.file))continue;
      const refs=references(graph,path,info,coverage);
      if(!refs.found.size&&!info.closedRecords.length&&!info.predicateCallbacks.length)continue;
      const outcomes=[], emitted=new Set();
      for(const c of info.nodes) {
        if(info.locals.get(c.name)===graph.unknown)continue;
        if((graph.known.has(path+'\0'+c.name)||graph.localOwner(path,c.name))&&!modules.get(path)?.functions.some(f=>f.name===c.name))continue;
        const result=tryFunction(c,refs,info)??stringGuard(c.node,refs,info,c.name);
        if(result&&c.exported&&!result.lowered.exported){result.lowered.exported=true;result.lowered.code=result.lowered.code.replace(/^pub\(crate\) /,'pub ');}
        if(result){outcomes.push({result,start:c.node.getStart(info.file),kind:'declaration'});emitted.add(c.node);}
      }
      function closures(n){
        if(ts.isArrowFunction(n)&&!info.nodes.some(x=>x.node===n)){
          const start=n.getStart(info.file),name='linked_arrow_at_'+start;
          if(!info.moduleNames.has(name)){
            const result=stringGuard(n,refs,info,name);
            if(result){outcomes.push({result,start,kind:'arrow'});emitted.add(n);}
          }
        }
        ts.forEachChild(n,closures);
      }
      closures(info.file);
      for(const c of info.nodes)if((graph.known.has(path+'\0'+c.name)||graph.localOwner(path,c.name))&&!modules.get(path)?.functions.some(f=>f.name===c.name))emitted.add(c.node);
      outcomes.push(...lowerLinkedConsumers(info,refs,emitted,(candidate,aggregate)=>tryFunction(candidate,refs,info,true,aggregate)));
      if(!outcomes.length)continue;
      const wrappers=new Map(), patterns=[], funcs=[],code=[];
      for(const {result,start,kind,...site} of outcomes){
        const {lowered,linked}=result;
        let body=lowered.code;
        for(const literal of lowered.patterns){
          const p=result.patterns.get(literal),name='compiled_'+lowered.name+'_'+p.id;
          body=body.replaceAll(p.id+'()',name+'()');
          patterns.push('fn '+name+"() -> &'static crate::scalar_pattern::Pattern { static P: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new(); P.get_or_init(|| "+rustPattern(p)+') }');
        }
        for(const item of linked)if(item.owner.kind==='function')wrappers.set(item.name,rustWrapper(item.name,item.owner));
        code.push(body);
        funcs.push({name:lowered.name,exported:lowered.exported,params:lowered.params,type:lowered.type,start,kind,...site,
          domain:lowered.domain??'initialized modules with standard ECMAScript built-ins; UTF-16 strings, IEEE-754 numbers, booleans, and dense own-data arrays for typed array arguments',
          dependencies:linked.map(({owner:o,buildSpecifiers})=>({path:o.path,name:o.name,kind:o.kind,rust:o.rust,...(buildSpecifiers?.length&&{buildSpecifiers})}))});
        if(lowered.exported&&!site.captures?.length&&lowered.params.every(p=>Object.hasOwn(scalarRust,p.type))&&Object.hasOwn(scalarRust,lowered.type)&&!graph.known.has(path+'\0'+lowered.name)){
          graph.remember(path,lowered.name,{kind:'function',path,name:lowered.name,type:lowered.type,params:lowered.params.map(p=>p.type),
            rust:'crate::linked_functions::'+wireModuleId(path)+'::f_'+lowered.name});changed=true;
        }
      }
      const selected=new Set(funcs.filter(f=>f.kind==='declaration').map(f=>f.name));
      const complete=funcs.every(f=>f.kind==='declaration'&&f.type!=='linked-json'&&!f.captures?.length)&&whole(info,selected,graph);
      if(complete&&!graph.ready.has(path)){graph.ready.add(path);changed=true;}
      modules.set(path,{whole:complete,functions:funcs,dependencies:[...new Set(funcs.flatMap(f=>f.dependencies.map(d=>d.path)))],
        code:['#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]',...(funcs.some(f=>f.type==='json-predicate')?[predicateCallbackImports]:[]),...wrappers.values(),...patterns,...code,''].join('\n\n')});
    }
  }while(changed);
  linkArrayCallers(modules,graph,options.eligible??sources,sources,{
    allowed:path=>propertyReaderInput(path)&&!path.startsWith('packages/boot/'),
    checkerFor:(path,file)=>preloadChecker(new Map([[path,file]])),moduleId:wireModuleId,
  });
  const rows=[...modules.values()].flatMap(m=>m.functions);
  coverage.declarations=rows.filter(r=>r.kind==='declaration').length;
  coverage.closures=rows.filter(r=>r.kind==='arrow'||r.kind==='callable').length;
  coverage.expressions=rows.filter(r=>r.kind==='expression').length;
  const used=new Set(rows.flatMap(r=>r.dependencies.flatMap(d=>d.buildSpecifiers??[])));
  const buildEvidence=[...used].sort().map(k=>graph.buildEvidence.get(k));
  coverage.buildSpecifiers=buildEvidence.length;
  return {modules,coverage,buildEvidence};
}

