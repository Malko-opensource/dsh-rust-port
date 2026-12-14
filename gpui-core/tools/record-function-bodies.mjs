import ts from 'typescript';
import {createHash} from 'node:crypto';
import {pinnedModule} from './remote-errors.mjs';
import {scalarFunctions} from './scalar-functions.mjs';

const S=ts.SyntaxKind, unavailable=Symbol('outside wire record function subset');
const must=v=>{if(!v)throw unavailable;return v;};
const plain=n=>typeof n==='string' && /^[A-Za-z_][A-Za-z0-9_]*$/.test(n);
const primitive=t=>({[S.StringKeyword]:'string',[S.NumberKeyword]:'number',[S.BooleanKeyword]:'boolean'})[t?.kind];
const rustScalar={string:'Vec<u16>',number:'f64',boolean:'bool'};
const defaultValue={string:'vec![]',number:'0.0',boolean:'false'};
const f=ts.factory, printer=ts.createPrinter({removeComments:true});
const bool=v=>v?f.createTrue():f.createFalse();
const choose=(cond,a,b)=>f.createConditionalExpression(cond,undefined,a,undefined,b);
const binary=(a,op,b)=>f.createBinaryExpression(a,op,b);
const not=a=>f.createPrefixUnaryExpression(S.ExclamationToken,a);
const nullType=t=>ts.isLiteralTypeNode(t)&&t.literal.kind===S.NullKeyword;
const prototypeNames=new Set(Object.getOwnPropertyNames(Object.prototype));
const textUnion=t=>!!t && (ts.isUnionTypeNode(t)?t.types:[t]).every(x=>ts.isLiteralTypeNode(x)&&ts.isStringLiteral(x.literal));
export const recordBodySupport=()=>[
  'pub(super) fn present<T>(value: &crate::wire::MaybeMissing<T>) -> Option<&T> {',
  '    match value { crate::wire::MaybeMissing::Missing => None, crate::wire::MaybeMissing::Present(v) => Some(v) }',
  '}', '',
].join('\n');

function catalog(sources,registries,layouts,packages) {
  const types=new Map(), byRust=new Map(), files=new Map(), memo=new Map(),digests=new Map();
  const typeKey=(p,n)=>p+'\0'+n;
  function file(p) {
    if(!files.has(p)) files.set(p,ts.createSourceFile(p,sources.get(p).toString('utf8'),ts.ScriptTarget.Latest,true));
    return files.get(p);
  }
  for(const [rows,group] of [[registries.recordsOnWire,'wire_records'],[registries.nativeContracts,'contracts'],[registries.branded,'brands']]) {
    for(const row of rows??[]) {
     if(!sources.has(row.path))continue;
     if(!digests.has(row.path)){
       const bytes=Buffer.from(sources.get(row.path));
       digests.set(row.path,createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex'));
     }
     if(digests.get(row.path)!==row.gitBlob)throw Error('stale record function type source: '+row.path);
     for(const entry of row.types){
      const n=entry.name??entry;
      const rust='crate::'+group+'::'+row.module+'::T_'+n;
      const t={path:row.path,name:n,rust};
      if(group==='contracts')Object.assign(t,{kind:'string',repr:'domain'});
      else if(group==='brands')Object.assign(t,{kind:entry.primitive==='String'?'string':'number',repr:'brand'});
      else {
        const list=layouts.get(row.path)?.get(n);
        if(!list)continue;
        t.kind='record';t.fields=new Map();
        const ids=new Set();
        for(const {member,target} of list) {
          const name=member.name.text;let id='f_'+name.replace(/[^A-Za-z0-9_]/g,'_');
          while(ids.has(id))id+='_';ids.add(id);
          t.fields.set(name,{id,target,member,optional:!!member.questionToken});
        }
      }
      types.set(typeKey(row.path,n),t);byRust.set(rust,t);
    }}
  }
  // Count unsupported star owners as ambiguous too. Looking only at registered
  // types could select the wrong Rust declaration from an ambiguous barrel.
  function resolve(path,name,seen=new Set()) {
    if(!path||!sources.has(path))return;
    const k=typeKey(path,name);if(memo.has(k))return memo.get(k);
    if(seen.has(k))throw unavailable;
    const next=new Set(seen).add(k), items=file(path).statements;
    const declared=items.filter(s=>s.name?.text===name && (ts.isTypeAliasDeclaration(s)||ts.isInterfaceDeclaration(s)||ts.isClassDeclaration(s)||ts.isEnumDeclaration(s)||ts.isModuleDeclaration(s)));
    if(declared.length) {must(declared.length===1);const type=types.get(k);must(type);memo.set(k,type);return type;}
    const imported=[];
    for(const s of items)if(ts.isImportDeclaration(s)){
      const list=s.importClause?.namedBindings;
      if(list&&ts.isNamedImports(list))for(const e of list.elements)if(e.name.text===name)imported.push([s.moduleSpecifier.text,(e.propertyName??e.name).text]);
    }
    const direct=[],stars=[];
    for(const s of items)if(ts.isExportDeclaration(s)){
      if(!s.exportClause){stars.push(s.moduleSpecifier?.text);continue;}
      if(ts.isNamedExports(s.exportClause))for(const e of s.exportClause.elements)if(e.name.text===name){
        const local=(e.propertyName??e.name).text;
        if(s.moduleSpecifier)direct.push([s.moduleSpecifier.text,local]);
        else if(local!==name)direct.push([null,local]);
      }
    }
    const targets=imported.length?imported:direct;
    if(targets.length){
      must(targets.length===1);
      const [spec,n]=targets[0],target=spec==null?path:pinnedModule(sources,packages,spec,path);
      const type=must(resolve(target,n,next));memo.set(k,type);return type;
    }
    let answer;
    for(const spec of stars){
      const target=must(spec && pinnedModule(sources,packages,spec,path));
      const other=resolve(target,name,next);if(other){must(!answer||answer.rust===other.rust);answer=other;}
    }
    if(answer)memo.set(k,answer);return answer;
  }
  function input(path,t) {
    if(ts.isParenthesizedTypeNode(t))return input(path,t.type);
    const scalar=primitive(t);
    if(scalar)return {kind:scalar,rust:scalar==='string'?'[u16]':rustScalar[scalar],repr:'primitive'};
    must(ts.isTypeReferenceNode(t)&&ts.isIdentifier(t.typeName));const name=t.typeName.text;
    if(t.typeArguments) {
      must((name==='Pick'||name==='Readonly') && !file(path).statements.some(s=>s.name?.text===name||
        ts.isImportDeclaration(s)&&(s.importClause?.name?.text===name||s.importClause?.namedBindings?.name?.text===name||
        s.importClause?.namedBindings?.elements?.some(e=>e.name.text===name))));
      const base=input(path,t.typeArguments[0]);must(base.kind==='record');
      if(name==='Readonly'){must(t.typeArguments.length===1);return base;}
      must(t.typeArguments.length===2);const keys=t.typeArguments[1];
      const names=(ts.isUnionTypeNode(keys)?keys.types:[keys]).map(t=>must(ts.isLiteralTypeNode(t)&&ts.isStringLiteral(t.literal)&&t.literal.text));
      must(names.every(k=>base.fields.has(k)));return {...base,fields:new Map(names.map(n=>[n,base.fields.get(n)])),projection:names};
    }
    return must(resolve(path,name));
  }
  function fieldType(owner,field) {
    const {target,member}=field;
    const nullable=target.startsWith('Nullable<')&&target.endsWith('>');
    const raw=nullable?target.slice(9,-1):target;
    const base=raw==='bool'?{kind:'boolean',repr:'bool'}:raw==='WireText'?{kind:'string',repr:'wire'}:
      raw==='WireNumber'?{kind:'number',repr:'wire'}:raw==='True'||raw==='False'?{kind:'boolean',repr:raw}:
      raw.startsWith('Vec<')?{kind:'array'}:byRust.get(raw)??byRust.get(owner.rust.slice(0,owner.rust.lastIndexOf('::')+2)+raw);
    if(base)return {...base,nullable};
    const t=member.type;
    const arms=t&&ts.isUnionTypeNode(t)?t.types.filter(x=>!nullType(x)&&x.kind!==S.UndefinedKeyword):t?[t]:[];
    if(/^N_\w+$/.test(raw)&&arms.length&&arms.every(textUnion))return {kind:'string',repr:'choices',nullable};
    // Even an opaque inner type supports testing presence/null. It must never
    // acquire a guessed representation or be available for value operations.
    return {kind:'opaque',nullable};
  }
  return {input,fieldType};
}

function sourceBindings(file) {
  const declared=new Set(), repeated=new Set(), allNames=new Set();
  function bind(n){
    if(!n)return;
    if(ts.isIdentifier(n)){
      if(declared.has(n.text))repeated.add(n.text);
      declared.add(n.text);
    }else if(ts.isBindingPattern(n))for(const e of n.elements)if(ts.isBindingElement(e))bind(e.name);
  }
  function traverse(n){if(ts.isIdentifier(n))allNames.add(n.text);ts.forEachChild(n,traverse);}
  traverse(file);
  function vars(n){
    if(ts.isFunctionLike(n)||ts.isClassLike(n)||ts.isModuleDeclaration(n))return;
    if(ts.isVariableDeclarationList(n)&&!(n.flags&ts.NodeFlags.BlockScoped)){
      for(const d of n.declarations)bind(d.name);
      return;
    }
    ts.forEachChild(n,vars);
  }
  for(const s of file.statements){
    if(ts.isVariableStatement(s))for(const d of s.declarationList.declarations)bind(d.name);
    else {
      if(!ts.isInterfaceDeclaration(s)&&!ts.isTypeAliasDeclaration(s))bind(s.name);
      if(ts.isImportDeclaration(s)&&s.importClause){
        bind(s.importClause.name);
        const list=s.importClause.namedBindings;
        if(list&&ts.isNamedImports(list))for(const e of list.elements)bind(e.name);
        else if(list)bind(list.name);
      }else vars(s);
    }
  }
  let prefix='__wire_field';while([...allNames].some(n=>n.startsWith(prefix)))prefix+='_';
  return {declared,repeated,prefix};
}

function lower(path,file,s,ctx,sourceNames) {
  const name=s.name.text;must(plain(name)&&s.type&&s.body&&!s.typeParameters&&!s.asteriskToken&&
    s.modifiers?.every(m=>m.kind===S.ExportKeyword));
  const params=new Map(),reads=new Map(),flat=new Map(),{prefix}=sourceNames;
  must(!sourceNames.repeated.has(name));
  let typed=false;
  for(const p of s.parameters) {
    must(ts.isIdentifier(p.name)&&plain(p.name.text)&&!params.has(p.name.text)&&p.type&&!p.questionToken&&!p.initializer&&!p.dotDotDotToken&&!p.modifiers);
    const desc=ctx.input(path,p.type),n=p.name.text;
    const borrowed=desc.repr!=='primitive'||desc.kind==='string';
    if(desc.repr!=='primitive')typed=true;
    params.set(n,{...desc,source:p.type.getText(file),name:n,arg:'p_'+n,signature:(borrowed?'&':'')+desc.rust});
  }
  must(typed);
  const predicate=ts.isTypePredicateNode(s.type)&&!s.type.assertsModifier;
  const arms=ts.isUnionTypeNode(s.type)?s.type.types:[s.type];
  const optional=arms.some(t=>t.kind===S.UndefinedKeyword);
  const out=predicate?'boolean':primitive(arms.find(t=>t.kind!==S.UndefinedKeyword));
  must(out&&(predicate||arms.length===(optional?2:1)));
  let hasShadowedUndefined=false;
  function checkBindings(n) {
    if(ts.isFunctionLike(n)||ts.isClassLike(n))throw unavailable;
    if(ts.isVariableDeclaration(n)) {
      must(ts.isIdentifier(n.name)&&!params.has(n.name.text));
      if(n.name.text==='undefined')hasShadowedUndefined=true;
    }
    ts.forEachChild(n,checkBindings);
  }
  checkBindings(s.body);
  hasShadowedUndefined ||= params.has('undefined') || sourceNames.declared.has('undefined');
  function add(type,code) {
    const key=type+'\0'+code;
    if(!flat.has(key))flat.set(key,{name:prefix+flat.size,type,code});
    return f.createIdentifier(flat.get(key).name);
  }
  function raw(n){
    if(ts.isParenthesizedExpression(n))return raw(n.expression);
    if(ts.isIdentifier(n)&&params.has(n.text)){
      const p=params.get(n.text);return {t:p,ref:p.repr==='primitive'&&p.kind!=='string'?'&'+p.arg:p.arg,key:n.text};
    }
    if(!ts.isPropertyAccessExpression(n)&&!ts.isElementAccessExpression(n))return;
    if(n.questionDotToken)return;
    const base=raw(n.expression);if(!base)return;
    const key=ts.isPropertyAccessExpression(n)?n.name.text:ts.isStringLiteral(n.argumentExpression)?n.argumentExpression.text:undefined;
    if(base.t.kind==='array'&&key==='length'&&!base.maybe&&!base.t.nullable)return {t:{kind:'number',repr:'length'},ref:base.ref,key:base.key+'.length'};
    if(base.t.kind!=='record'||base.maybe||base.t.nullable)return;
    const member=base.t.fields.get(key);if(!member)return;
    if(member.optional && prototypeNames.has(key))throw unavailable;
    const id=plain(key)?base.key+'.'+key:base.key+'['+JSON.stringify(key)+']';
    reads.set(id,{access:id,field:member.id,optional:member.optional,target:member.target});
    return {t:ctx.fieldType(base.t,member),ref:'&('+base.ref+').'+member.id,maybe:member.optional,key:id};
  }
  const isUndefined=n=>!hasShadowedUndefined&&ts.isIdentifier(n)&&n.text==='undefined';
  function direct(r,v) {
    const {kind,repr}=r.t;
    if(repr==='length')return '('+v+').len() as f64';
    if(repr==='primitive')return kind==='string'?v:'*('+v+')';
    if(repr==='wire')return kind==='string'?'('+v+').0.as_slice()':'('+v+').get()';
    if(repr==='brand')return kind==='string'?'('+v+').value().0.as_slice()':'*('+v+').value()';
    if(repr==='bool')return '*('+v+')';
    if(repr==='True'||repr==='False')return repr.toLowerCase();
    if(repr==='choices'||repr==='domain')return '('+v+').'+(repr==='choices'?'wire_value':'as_str')+'().encode_utf16().collect::<Vec<u16>>()';
    throw unavailable;
  }
  function maybeRef(r) {
    const opt=r.maybe?'super::value::present('+r.ref+')':'Some('+r.ref+')';
    return r.t.nullable?opt+'.and_then(|v| v.as_ref())':opt;
  }
  function value(r,guard=false) {
    must(defaultValue[r.t.kind]!==undefined);
    let code;
    if(r.maybe||r.t.nullable){
      must(guard);code=maybeRef(r)+'.map(|v| '+direct(r,'v')+').unwrap_or_default()';
    }else code=direct(r,r.ref);
    if(r.t.repr==='domain'||r.t.repr==='choices')code='&('+code+')';
    return add(r.t.kind,code);
  }
  function missing(r){return r.maybe?add('boolean','('+r.ref+').is_missing()'):bool(false);}
  function has(r){return r.maybe||r.t.nullable?add('boolean',maybeRef(r)+'.is_some()'):bool(true);}
  function nul(r){
    if(!r.t.nullable)return bool(false);
    return add('boolean',r.maybe?'super::value::present('+r.ref+').is_some_and(|v| v.is_none())':'('+r.ref+').is_none()');
  }
  function guard(n) {
    if(!ts.isBinaryExpression(n)||![S.EqualsEqualsEqualsToken,S.ExclamationEqualsEqualsToken].includes(n.operatorToken.kind))return;
    for(const [node,lit] of [[n.left,n.right],[n.right,n.left]]) {
      if(!isUndefined(lit)&&lit.kind!==S.NullKeyword)continue;
      const r=raw(node);if(!r)return;
      const undef=isUndefined(lit),pred=undef?missing(r):nul(r);
      return {r,eq:n.operatorToken.kind===S.EqualsEqualsEqualsToken,
        proves:undef?!r.t.nullable:!r.maybe,pred};
    }
  }
  let transformer;
  function walk(n,safe=new Set()) {
    const r=raw(n);if(r && !['array','record','opaque'].includes(r.t.kind))return value(r,safe.has(r.key));
    if(ts.isBinaryExpression(n)){
      const test=guard(n);if(test)return test.eq?test.pred:not(test.pred);
      const a=raw(n.left), b=raw(n.right);
      if(n.operatorToken.kind===S.QuestionQuestionToken && a) return choose(has(a),value(a,true),walk(n.right,safe));
      const op=n.operatorToken.kind;
      if([S.EqualsEqualsEqualsToken,S.ExclamationEqualsEqualsToken].includes(op) && ((a?.maybe||a?.t.nullable)&&(!b?.maybe&&!b?.t.nullable)||(b?.maybe||b?.t.nullable)&&(!a?.maybe&&!a?.t.nullable))) {
        const opt=(a?.maybe||a?.t.nullable)?a:b, other=opt===a?n.right:n.left;
        const eq=binary(has(opt),S.AmpersandAmpersandToken,binary(value(opt,true),S.EqualsEqualsEqualsToken,walk(other,safe)));
        return op===S.EqualsEqualsEqualsToken?eq:not(eq);
      }
    }
    if(ts.isConditionalExpression(n)) {
      const g=guard(n.condition);const narrowed=new Set(safe);
      if(g?.proves)narrowed.add(g.r.key);
      return choose(walk(n.condition,safe),walk(n.whenTrue,g&&!g.eq?narrowed:safe),walk(n.whenFalse,g&&g.eq?narrowed:safe));
    }
    if(ts.isIdentifier(n)&&params.has(n.text))throw unavailable;
    if(ts.isPropertyAccessExpression(n))
      return f.updatePropertyAccessExpression(n,walk(n.expression,safe),n.name);
    return ts.visitEachChild(n,child=>walk(child,safe),transformer);
  }
  const defaultNode=()=>out==='string'?f.createStringLiteral(''):out==='number'?f.createNumericLiteral(0):bool(false);
  function optionalExpr(n){
    if(isUndefined(n))return [bool(false),defaultNode()];
    const r=raw(n);
    if(r){must(!r.t.nullable&&r.t.kind===out);return [has(r),value(r,true)];}
    if(ts.isBinaryExpression(n)&&n.operatorToken.kind===S.QuestionQuestionToken){
      const a=must(raw(n.left)),[bp,bv]=optionalExpr(n.right);
      return [binary(has(a),S.BarBarToken,bp),choose(has(a),value(a,true),bv)];
    }
    if(ts.isConditionalExpression(n)){const [lp,lv]=optionalExpr(n.whenTrue),[rp,rv]=optionalExpr(n.whenFalse);
      return [choose(walk(n.condition),lp,rp),choose(walk(n.condition),lv,rv)];}
    return [bool(true),walk(n)];
  }
  const bodies=[];
  const transform=ts.transform(s.body,[context=>node=>{
    transformer=context;
    if(optional) {
      must(node.statements.length===1&&ts.isReturnStatement(node.statements[0])&&node.statements[0].expression);
      const [p,v]=optionalExpr(node.statements[0].expression);
      for(const [n,type,expr] of [['ready','boolean',p],['body',out,v]])bodies.push([n,type,f.createBlock([f.createReturnStatement(expr)])]);
    }else bodies.push(['body',out,walk(node)]);
    return node;
  }]);
  transform.dispose();
  const args=[...flat.values()],formals=args.map(x=>x.name+':'+x.type).join(',');
  const module='body_'+name,actual=args.map(x=>x.code).join(', ');
  // Only inert local scalar constants needed by the original body may be
  // resolved by the scalar translator. Other source statements stay pending.
  const constants=[];
  const names=new Set();
  for(const stmt of file.statements) if(ts.isVariableStatement(stmt)&&
    (stmt.declarationList.flags&ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const && !stmt.modifiers?.some(m=>m.kind!==S.ExportKeyword)){
    for(const d of stmt.declarationList.declarations) if(ts.isIdentifier(d.name)&&d.initializer&&
        (ts.isStringLiteralLike(d.initializer)||ts.isNumericLiteral(d.initializer)||[S.TrueKeyword,S.FalseKeyword].includes(d.initializer.kind))) {
      if(names.has(d.name.text)||sourceNames.repeated.has(d.name.text))continue;names.add(d.name.text);
      constants.push('const '+d.getText(file)+';');
    }
  }
  // Preserve binding shadowing when isolating a function. An imported Math,
  // Number, etc. must never become the JavaScript intrinsic in the surrogate.
  const shadowed=[...sourceNames.declared].filter(n=>plain(n)&&!names.has(n)).map(n=>'declare const '+n+':unknown;');
  const text=constants.concat(shadowed,bodies.map(([n,type,body])=>'export function '+prefix+n+'('+formals+'):'+type+' '+printer.printNode(ts.EmitHint.Unspecified,body,file))).join('\n');
  const inner=scalarFunctions(path,text);must(inner&&inner.functions.length===bodies.length);
  const result=optional?'crate::wire::MaybeMissing<'+rustScalar[out]+'>':rustScalar[out];
  const call=module+'::f_'+prefix+'body('+actual+')';
  const wrapped=optional?'if '+module+'::f_'+prefix+'ready('+actual+') { crate::wire::MaybeMissing::Present('+call+') } else { crate::wire::MaybeMissing::Missing }':call;
  const signature=[...params.values()].map(p=>p.arg+': '+p.signature).join(', ');
  return {name,params:[...params.values()].map(p=>({name:p.name,type:p.source,rust:p.signature,...(p.projection&&{projection:p.projection})})),
    result,sourceReturn:s.type.getText(file),line:file.getLineAndCharacterOfPosition(s.getStart(file)).line+1,
    fields:[...reads.values()],domain:'initialized module, standard ECMAScript built-ins, JSON-decoded own data properties and typed primitive or brand arguments',
    code:'mod '+module+' {\n'+inner.code+'\n}\npub fn f_'+name+'('+signature+') -> '+result+' {\n    '+wrapped+'\n}'};
}

export function recordFunctionBodies(sources,registries,{wireLayouts,packages=new Map(),eligible=sources}={}) {
  const ctx=catalog(sources,registries,wireLayouts,packages),result=new Map();
  for(const path of eligible.keys()) {
    const source=sources.get(path);if(!source)continue;
    const file=ts.createSourceFile(path,source.toString('utf8'),ts.ScriptTarget.Latest,true);
    if(file.parseDiagnostics.length||!ts.isExternalModule(file))continue;
    const names=new Map(),functions=[],chunks=[],sourceNames=sourceBindings(file);
    for(const s of file.statements)if(s.name&&ts.isIdentifier(s.name))names.set(s.name.text,(names.get(s.name.text)??0)+1);
    for(const s of file.statements)if(ts.isFunctionDeclaration(s)&&s.name&&names.get(s.name.text)===1&&s.modifiers?.some(m=>m.kind===S.ExportKeyword)){
      try {
        const {code,...fn}=lower(path,file,s,ctx,sourceNames);functions.push(fn);chunks.push(code);
      }catch(e){if(e!==unavailable)throw e;}
    }
    if(functions.length)result.set(path,{functions,code:'#![allow(non_snake_case, unused_variables, dead_code)]\n'+chunks.join('\n\n')+'\n'});
  }
  return result;
}
