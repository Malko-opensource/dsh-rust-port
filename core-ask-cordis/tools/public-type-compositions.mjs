import ts from 'typescript';
import {callableType,callableSupport} from './public-type-callables.mjs';
import {recordProducts} from './public-type-products.mjs';
import {createHash} from 'node:crypto';
import {parseModule,units} from './language.mjs';
import {wireModuleId} from './wire-catalog.mjs';
import {openParameters,parametersIn,applyTemplate,stringSupport} from './public-type-templates.mjs';
import {primitiveUnion,tryJsonFamily,dictionarySupport,numberLiteral,opaqueSupport} from './public-type-collections.mjs';
import {pinnedModule} from './remote-errors.mjs';
import {publicTypeGraph,readProtocol,nominalFamily,proof,plain,isPublic,unrepresented} from './public-type-graph.mjs';

const K=ts.SyntaxKind;
const typeDecl=n=>ts.isInterfaceDeclaration(n)||ts.isTypeAliasDeclaration(n);
const key=(path,name)=>path+'\0'+name;
const localType=(path,name)=>'crate::public_types::'+wireModuleId(path)+'::T_'+name;
const nil=t=>ts.isLiteralTypeNode(t)&&t.literal.kind===K.NullKeyword;
const escapeId=t=>Buffer.from(t,'utf8').toString('hex');
const plainRef=n=>ts.isTypeReferenceNode(n)&&ts.isIdentifier(n.typeName);
const plainField=n=>n&&(ts.isIdentifier(n)||ts.isStringLiteral(n))&&n.text.isWellFormed();
const frozen=t=>t.frozen??(t.shape==='scalar'?t.rust:undefined);
const optional=(type,kind)=>({rust:'super::'+kind+'<'+type.rust+'>',shape:kind,
  frozen:frozen(type)&&'super::'+kind+'<'+frozen(type)+'>'});

// A literal domain is structural in TypeScript. Repeated instantiations using
// another alias, another source file, or a different union order must share
// the same Rust element type. Hash UTF-16 data without scalar normalization.
function stringDomain(values){
  const sorted=[...new Set(values)].sort(),id='S_'+createHash('sha256').update(JSON.stringify(sorted)).digest('hex');
  return {id,values:sorted};
}
function domainCode({id,values}){
  return '#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum '+id+' { '+values.map((_,i)=>'V'+i).join(', ')+' }\n'+
    'impl '+id+' { pub fn units(self)->&\u0027static [u16]{match self{'+values.map((v,i)=>'Self::V'+i+' => &['+units(v).join(',')+']').join(',')+'}} pub fn from_units(value:&[u16])->Option<Self>{'+
    values.map((_,i)=>'if value==Self::V'+i+'.units(){return Some(Self::V'+i+');}').join('')+'None} }';
}
export function publicTypeSupport(methodNames=[],markers=[],domains=new Map()){
  return [
    'use std::rc::Rc;', 'use std::marker::PhantomData;',
    '#[derive(Debug, Clone, PartialEq)] pub enum MaybeMissing<T> { Missing, Present(T) }',
    '#[derive(Debug, Clone, PartialEq)] pub enum MaybeUndefined<T> { Undefined, Value(T) }',
    '#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct Undefined;',
    '#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct Null;',
    'pub type Nullable<T> = Option<T>;',
    'pub struct Snapshot<T>(Rc<T>);',
    'impl<T> Clone for Snapshot<T> { fn clone(&self)->Self{Self(self.0.clone())} }',
    'impl<T> Snapshot<T> { pub fn freeze(value:T)->Self{Self(Rc::new(value))} pub fn as_value(&self)->&T{&self.0} pub fn same_snapshot(&self,other:&Self)->bool{Rc::ptr_eq(&self.0,&other.0)} }',
    'pub struct NativeArray<T>(Rc<std::cell::RefCell<Vec<MaybeMissing<T>>>>);',
    'pub struct ReadonlyArray<T>(Rc<std::cell::RefCell<Vec<MaybeMissing<T>>>>);',
    'impl<T> Clone for NativeArray<T>{fn clone(&self)->Self{Self(self.0.clone())}}',
    'impl<T> Clone for ReadonlyArray<T>{fn clone(&self)->Self{Self(self.0.clone())}}',
    'impl<T> NativeArray<T>{pub fn new(slots:Vec<MaybeMissing<T>>)->Self{Self(Rc::new(std::cell::RefCell::new(slots)))} pub fn readonly(&self)->ReadonlyArray<T>{ReadonlyArray(self.0.clone())} pub fn replace_slots(&self,slots:Vec<MaybeMissing<T>>){*self.0.borrow_mut()=slots} pub fn same_array(&self,other:&Self)->bool{Rc::ptr_eq(&self.0,&other.0)}}',
    'impl<T> ReadonlyArray<T>{pub fn new(slots:Vec<MaybeMissing<T>>)->Self{NativeArray::new(slots).readonly()} pub fn same_array(&self,other:&Self)->bool{Rc::ptr_eq(&self.0,&other.0)}}',
    'impl<T:Clone> NativeArray<T>{pub fn slots(&self)->Vec<MaybeMissing<T>>{self.0.borrow().clone()}}',
    'impl<T:Clone> ReadonlyArray<T>{pub fn slots(&self)->Vec<MaybeMissing<T>>{self.0.borrow().clone()}}',
    ...['NativeArray','ReadonlyArray'].map(name=>'impl<T:Clone> '+name+'<T>{pub fn slot_length(&self)->usize{self.0.borrow().len()}pub fn slot(&self,i:usize)->MaybeMissing<T>{self.0.borrow().get(i).cloned().unwrap_or(MaybeMissing::Missing)}}'),
    'pub type FrozenArray<T> = Snapshot<Vec<MaybeMissing<T>>>;',dictionarySupport,opaqueSupport,callableSupport,
    'pub type Thrown = Rc<dyn std::any::Any>;',
    'pub struct Reader<M,T> { observe: Rc<dyn Fn()->Result<T,Thrown>>, marker: PhantomData<fn()->M> }',
    'impl<M,T> Clone for Reader<M,T> { fn clone(&self)->Self{Self{observe:self.observe.clone(),marker:PhantomData}} }',
    'impl<M,T> Reader<M,T> { pub fn bind(f:impl Fn()->Result<T,Thrown> + \u0027static)->Self{Self{observe:Rc::new(f),marker:PhantomData}} pub fn same_reference(&self,other:&Self)->bool{Rc::ptr_eq(&self.observe,&other.observe)} }',
    ...[...domains.keys()].sort().map(k=>domainCode(domains.get(k))),
    ...[...new Set(markers)].sort().map(n=>{if(!plain(n))throw Error('invalid nominal marker');return 'pub enum '+n+' {}';}),
    ...[...new Set(methodNames)].sort().map(n=>{
      if(!plain(n))throw Error('invalid native method name');
      return 'pub enum M_'+n+' {} impl<T> Reader<M_'+n+',T> { pub fn m_'+n+'(&self)->Result<T,Thrown>{(self.observe)()} }';
    }), '',
  ].join('\n');
}

export function publicTypeCompositions(sources,registries,{packages=new Map(),eligible=sources,candidates=eligible}={}){
  const g=publicTypeGraph(sources,packages),known=new Map(),runtime=new Map(),existing=new Set(),digests=new Map();
  let refDepth=0;
  function behind(fn){refDepth++;try{return fn();}finally{refDepth--;}}
  const done=new Map(),active=new Map(),genericStack=new Set(),defaultStack=new Set(),unsupported=new Set(),reasons={};
  const modules=new Map(),roots=new Map(),canonical=new Map();
  function digest(path){
    if(!digests.has(path)){const b=Buffer.from(sources.get(path));digests.set(path,createHash('sha1').update('blob '+b.length+'\0').update(b).digest('hex'));}
    return digests.get(path);
  }
  function check(row){
    if(!sources.has(row.path))return false;
    if(row.gitBlob!==digest(row.path)||!plain(row.module))throw Error('stale public type registry: '+row.path);
    return true;
  }
  for(const [group,items]of [['contracts',registries.nativeContracts],['brands',registries.branded],['wire_records',registries.recordsOnWire]]){
    for(const r of items??[])if(check(r))for(const t of r.types){
      const n=t.name??t;if(!plain(n))continue;existing.add(key(r.path,n));
      if(group!=='wire_records'){
        let literals;
        if(group==='contracts')try{const d=g.safe(g.at(r.path,n));literals=domain(d.path,proof(d.node.type));}catch(e){if(e!==unrepresented)throw e;}
        known.set(key(r.path,n),{domain:literals,stringAccess:literals?'as_str':undefined,rust:'crate::'+group+'::'+r.module+'::T_'+n,shape:'scalar',stringType:group==='contracts'||t.primitive==='String',owners:[r.path]});}
    }
  }
  for(const r of registries.branded??[])if(sources.has(r.path))for(const t of r.types){
    try{
      const d=g.safe(g.at(r.path,t.name)),a=d.node.type;
      proof(a&&plainRef(a)&&a.typeArguments?.length===1&&ts.isLiteralTypeNode(a.typeArguments[0])&&ts.isStringLiteral(a.typeArguments[0].literal)&&a.typeArguments[0].literal.text===t.label&&plain(t.label));
      const family=nominalFamily(g,g.at(r.path,a.typeName.text));
      proof(family.primitive===t.primitive);
      canonical.set(key(family.family,t.label),'crate::brands::B_'+t.label);
      const row=known.get(key(r.path,t.name));if(row){
        row.nominal={family:family.family,primitive:t.primitive,label:t.label,marker:'crate::brands::B_'+t.label};
        row.owners=[...new Set([...row.owners,...g.traceQualified(r.path,a.typeName),...family.owners])];
      }
    }catch(e){if(e!==unrepresented)throw e;}
  }
  for(const r of registries.rust??[])if(check(r)){
    const m=parseModule(r.path,sources.get(r.path).toString('utf8'));
    runtime.set(r.path,new Map([...m.functions,...m.constants].map(x=>[x.name,{name:x.name,pub:x.exported,rust:'crate::translated::'+r.module+'::'+x.rust,symbol:x.rust}])));
  }

  const note=(code,ctx)=>ctx.proofs.add(code);
  function resolved(path,name,ctx){
    const d=g.safe(g.qualified(path,name));
    for(const p of g.traceQualified(path,name))ctx.owners.add(p);
    return d;
  }
  function constInitializer(path,name,owners){
    if(owners)for(const p of g.trace(path,name,true,'value'))owners.add(p);
    const d=g.safe(g.at(path,name,'value')),v=d.node;
    proof(ts.isVariableDeclaration(v)&&v.initializer&&ts.isVariableDeclarationList(v.parent)&&(v.parent.flags&ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const);
    let x=v.initializer,constant=false;
    while(ts.isParenthesizedExpression(x))x=x.expression;
    if(ts.isAsExpression(x)&&plainRef(x.type)&&x.type.typeName.text==='const'&&!x.type.typeArguments){
      x=x.expression;constant=true;while(ts.isParenthesizedExpression(x))x=x.expression;
    }
    return {v,x,constant};
  }
  function constText(path,name,owners){
    const {v,x}=constInitializer(path,name,owners);proof(ts.isStringLiteralLike(x));
    proof(!v.type||ts.isLiteralTypeNode(v.type)&&ts.isStringLiteral(v.type.literal)&&v.type.literal.text===x.text);return x.text;
  }
  function tupleDomain(path,t,owners){
    let obj=t.objectType;while(ts.isParenthesizedTypeNode(obj))obj=obj.type;
    proof(t.indexType.kind===K.NumberKeyword&&ts.isTypeQueryNode(obj)&&ts.isIdentifier(obj.exprName)&&!obj.typeArguments);
    const {v,x,constant}=constInitializer(path,obj.exprName.text,owners);
    proof(!v.type&&constant&&ts.isArrayLiteralExpression(x)&&x.elements.length&&x.elements.every(ts.isStringLiteralLike));
    return x.elements.map(l=>l.text);
  }
  function domain(path,t,seen=new Set(),env,owners){
    if(plainRef(t)&&!t.typeArguments&&env?.has(t.typeName.text))return proof(env.get(t.typeName.text).domain);
    if(ts.isIndexedAccessTypeNode(t))return tupleDomain(path,t,owners);
    if(ts.isParenthesizedTypeNode(t))return domain(path,t.type,seen,env,owners);
    if(ts.isLiteralTypeNode(t)&&ts.isStringLiteral(t.literal))return [t.literal.text];
    if(ts.isUnionTypeNode(t))return t.types.flatMap(n=>domain(path,n,seen,env,owners));
    if(ts.isTypeQueryNode(t)&&ts.isIdentifier(t.exprName)&&!t.typeArguments)return [constText(path,t.exprName.text,owners)];
    if(plainRef(t)&&!t.typeArguments){
      const d=g.safe(g.at(path,t.typeName.text)),k=key(d.path,d.name);proof(!seen.has(k)&&ts.isTypeAliasDeclaration(d.node)&&!d.node.typeParameters);
      if(owners)for(const p of g.trace(path,t.typeName.text,true))owners.add(p);
      return domain(d.path,d.node.type,new Set(seen).add(k),undefined,owners);
    }
    throw unrepresented;
  }
  function finite(path,t,ctx,hint){
    const values=[...new Set(domain(path,t,new Set(),ctx.env,ctx.owners))];proof(values.length);
    const pool=stringDomain(values);ctx.domains.set(pool.id,pool);note(hint,ctx);
    return {rust:'crate::public_types::'+pool.id,shape:'scalar',stringType:true,literalDomain:pool,domain:pool.values,stringAccess:'units'};
  }
  const productBases=new WeakMap();
  function products(path,t,ctx){
    const generated=recordProducts(t);
    for(const {shape,base,names}of generated)if(base){
      proof(!ts.isIdentifier(base.typeName)||!ctx.env?.has(base.typeName.text));
      const d=resolved(path,base.typeName,ctx);
      proof(!d.node.typeParameters&&(ts.isInterfaceDeclaration(d.node)||ts.isTypeAliasDeclaration(d.node)&&ts.isTypeLiteralNode(d.node.type)));
      const model=build(d);
      proof(model.shape==='record'&&model.fields&&model.fields.every(f=>!names.has(f.name)));
      productBases.set(shape,model);ctx.deps.add(model);
    }
    note('record-intersection',ctx);
    return generated.map(r=>r.shape);
  }
  function nestedRecord(path,node,ctx){
    const id='N_'+ctx.name+'_'+ctx.next.id++;
    const result=record(path,node,ctx,id);
    ctx.enums.push(result.code);
    return {rust:'crate::public_types::'+wireModuleId(ctx.path)+'::'+id+(result.typeArgs??''),shape:'record',frozen:result.frozen};
  }
  function dataUnion(path,t,ctx){
    try{return finite(path,t,ctx,'finite-domain');}catch(e){if(e!==unrepresented)throw e;}
    const arms=[];
    function flatten(p,n,seen,env){
      if(ts.isParenthesizedTypeNode(n))return flatten(p,n.type,seen,env);
      if(ts.isIntersectionTypeNode(n)){for(const shape of products(p,n,{...ctx,env}))flatten(p,shape,seen,env);return;}
      if(ts.isUnionTypeNode(n)){for(const sub of n.types)flatten(p,sub,seen,env);return;}
      let s=n,kind,values,bindingHome=p;
      if(ts.isTypeReferenceNode(n)&&!n.typeArguments){
        proof(!ts.isIdentifier(n.typeName)||!env?.has(n.typeName.text));
        const d=resolved(p,n.typeName,ctx);proof(!seen.has(d));
        if(ts.isTypeAliasDeclaration(d.node)&&ts.isUnionTypeNode(d.node.type))return flatten(d.path,d.node.type,new Set(seen).add(d),undefined);
        s=ts.isInterfaceDeclaration(d.node)?d.node:proof(d.node.type);bindingHome=d.path;
      }
      const num=numberLiteral(s);
      if(s.kind===K.StringKeyword||ts.isLiteralTypeNode(s)&&ts.isStringLiteral(s.literal)){kind='string';if(ts.isLiteralTypeNode(s))values=[s.literal.text];}
      else if(s.kind===K.BooleanKeyword||ts.isLiteralTypeNode(s)&&[K.TrueKeyword,K.FalseKeyword].includes(s.literal.kind)){kind='boolean';if(ts.isLiteralTypeNode(s))values=[s.literal.kind];}
      else if(s.kind===K.NumberKeyword||num){kind='number';if(num)values=[num.number];}
      else if(s.kind===K.UndefinedKeyword||nil(s))kind=nil(s)?'null':'undefined';
      else if(ts.isArrayTypeNode(s)||ts.isTypeOperatorNode(s)&&s.operator===K.ReadonlyKeyword&&ts.isArrayTypeNode(s.type))kind='array';
      else {proof(ts.isTypeLiteralNode(s)||ts.isInterfaceDeclaration(s)||plainRef(s)&&s.typeName.text==='Record'&&!g.file(bindingHome).locals.has('Record')&&!env?.has('Record'));kind='object';}
      const tags=new Map();
      function tagsOf(s,parts){
        for(const m of s.members??[])if(ts.isPropertySignature(m)&&plainField(m.name)&&!m.questionToken&&m.type){
          const route=[...parts,m.name.text];if(ts.isTypeLiteralNode(m.type)){tagsOf(m.type,route);continue;}
          const xs=ts.isUnionTypeNode(m.type)?m.type.types:[m.type];
          if(xs.every(x=>ts.isLiteralTypeNode(x)&&(ts.isStringLiteral(x.literal)||[K.TrueKeyword,K.FalseKeyword].includes(x.literal.kind)||numberLiteral(x)))){
            tags.set(JSON.stringify(route),new Set(xs.map(x=>ts.isStringLiteral(x.literal)?'s:'+x.literal.text:numberLiteral(x)?'n:'+numberLiteral(x).number:'b:'+x.literal.kind)));
          }
        }
      }
      tagsOf(s,[]);arms.push({p,n,tags,env,kind,values});
    }
    flatten(path,t,new Set(),ctx.env);proof(arms.length>1);
    for(let i=0;i<arms.length;i++)for(const other of arms.slice(0,i)){
      const a=arms[i];if(a.kind!==other.kind){proof(!([a.kind,other.kind].includes('array')&&[a.kind,other.kind].includes('object')));continue;}
      if(a.values&&other.values&&a.values.every(v=>!other.values.includes(v)))continue;
      proof([...a.tags].some(([k,vs])=>other.tags.has(k)&&[...vs].every(v=>!other.tags.get(k).has(v))));
    }
    const id='U_'+ctx.name+'_'+ctx.next.id++,variants=arms.map(a=>lower(a.p,a.n,{...ctx,env:a.env}));
    const pathPrefix='crate::public_types::'+wireModuleId(ctx.path)+'::';
    const p=parametersIn(ctx,variants.map(v=>v.rust)),z=parametersIn(ctx,variants.map(frozen));
    ctx.enums.push('#[derive(Clone)] pub enum '+id+p.definition+' { '+variants.map((v,i)=>'V'+i+'('+v.rust+')').join(', ')+' }');
    const freezeId='R_'+id,canFreeze=variants.every(v=>frozen(v));
    if(canFreeze)ctx.enums.push('pub enum '+freezeId+z.definition+' { '+variants.map((v,i)=>'V'+i+'('+frozen(v)+')').join(', ')+' }');
    note(arms.every(a=>a.kind==='object')?'discriminated-object-union':'disjoint-value-union',ctx);
    return {rust:pathPrefix+id+p.application,shape:'union',frozen:canFreeze?pathPrefix+freezeId+z.application:undefined};
  }
  function recordView(path,t,ctx){
    const op=t.typeName.text,args=t.typeArguments;
    proof(args?.length===(op==='Readonly'?1:2)&&ts.isTypeReferenceNode(args[0])&&!args[0].typeArguments);
    proof(!ts.isIdentifier(args[0].typeName)||!ctx.env?.has(args[0].typeName.text));
    const d=resolved(path,args[0].typeName,ctx),r=build(d);proof(r.fields&&r.shape==='record');
    const keys=op==='Readonly'?[]:domain(path,args[1],new Set(),ctx.env,ctx.owners);
    if(op==='Pick')proof(keys.every(k=>r.fields.some(f=>f.name===k)));
    const fields=r.fields.filter(f=>op==='Readonly'||(op==='Pick')===keys.includes(f.name)).map(f=>op==='Readonly'?{...f,readonly:true}:f);
    proof(fields.length);
    const id='N_'+ctx.name+'_'+ctx.next.id++,inner='V_'+id;
    const owned=recordOutput(fields,ctx,id+'_Own');
    // A projected object can be supplied independently or viewed through a
    // full source reference. Both handles must keep seeing subsequent writes.
    const lines=[owned.code,'#[derive(Clone)] pub enum '+inner+' { Owned('+id+'_Own), Source('+r.rust+') }',
      '#[derive(Clone)] pub struct '+id+'('+inner+');','impl '+id+' {',
      '    pub fn new('+fields.map(f=>f.id+': '+f.rust).join(', ')+')->Self{Self('+inner+'::Owned('+id+'_Own::new('+fields.map(f=>f.id).join(', ')+')))}',
      '    pub fn from_source(v:&'+r.rust+')->Self{Self('+inner+'::Source(v.clone()))}',
      '    pub fn same_object(&self,other:&Self)->bool{match (&self.0,&other.0){('+inner+'::Owned(a),'+inner+'::Owned(b))=>a.same_object(b),('+inner+'::Source(a),'+inner+'::Source(b))=>a.same_object(b),_=>false}}',
      ...fields.map(f=>'    pub fn '+f.id+'(&self)->'+f.rust+'{match &self.0{'+inner+'::Owned(a)=>a.'+f.id+'(),'+inner+'::Source(a)=>a.'+f.id+'()}}'+
        (f.readonly?'':'\n    pub fn set_'+f.id+'(&self,v:'+f.rust+'){match &self.0{'+inner+'::Owned(a)=>a.set_'+f.id+'(v),'+inner+'::Source(a)=>a.set_'+f.id+'(v)}}')),
      '}'];
    ctx.enums.push(lines.join('\n'));ctx.deps.add(r);ctx.owners.add(d.path);note('mapped-record-view',ctx);
    return {rust:'crate::public_types::'+wireModuleId(ctx.path)+'::'+id,shape:'record',frozen:owned.frozen,fields};
  }
  function specialize(path,t,d,ctx){
    const node=d.node,params=node.typeParameters,args=t.typeArguments??[];
    proof(typeDecl(node)&&params?.length&&args.length<=params.length&&!genericStack.has(d));
    const env=new Map(),signature=[],argDeps=new Set(),argOwners=new Set([path]),argDomains=new Map(),argMethods=new Set(),argMarkers=new Set();
    const reserved=new Set(params.map(p=>p.name.text));proof(reserved.size===params.length);
    for(const [index,p]of params.entries()){
      const n=p.name.text;proof(plain(n)&&!env.has(n)&&!p.modifiers&&(!p.constraint||p.constraint.kind===K.StringKeyword));
      const supplied=index<args.length,actual=supplied?args[index]:proof(p.default);
      const home=supplied?path:d.path,scope={...ctx,env:supplied?ctx.env:env,deps:new Set(),owners:new Set(),domains:new Map(),methods:new Set(),markers:new Set()};
      let value;
      if(supplied)value=lower(home,actual,scope);
      else{
        proof(!defaultStack.has(p));
        function available(n){if(plainRef(n)&&reserved.has(n.typeName.text))proof(env.has(n.typeName.text));ts.forEachChild(n,available);}
        available(actual);defaultStack.add(p);
        try{value=lower(home,actual,scope);}finally{defaultStack.delete(p);}
      }
      for(const v of scope.methods){argMethods.add(v);ctx.methods.add(v);}
      for(const v of scope.markers){argMarkers.add(v);ctx.markers.add(v);}
      for(const [id,v] of scope.domains){argDomains.set(id,v);ctx.domains.set(id,v);}
      for(const v of scope.deps){argDeps.add(v);ctx.deps.add(v);}
      for(const v of scope.owners){argOwners.add(v);ctx.owners.add(v);}
      for(const v of value.argDeps??[])argDeps.add(v);
      for(const v of value.argOwners??[])argOwners.add(v);
      let literals;try{literals=domain(home,actual,new Set(),scope.env);}catch(e){if(e!==unrepresented)throw e;}
      if(p.constraint)proof(literals||value.rust==='crate::wire::WireText'||value.stringType);
      env.set(n,{...value,argDeps:[...argDeps],argOwners:[...argOwners],domain:literals,stringType:!!literals||value.stringType||value.rust==='crate::wire::WireText'});
      signature.push([value.literalDomain?'crate::public_types::'+value.literalDomain.id:value.rust,literals?stringDomain(literals).values:null]);
    }
    const digest=createHash('sha256').update(JSON.stringify([d.path,d.name,signature])).digest('hex');
    const ident='G_'+digest;
    proof(!g.file(d.path).locals.has(ident));
    let open;
    try{open=build(d);}catch(e){if(e!==unrepresented)throw e;}
    if(open?.parameters){
      const concrete=applyTemplate(open,env);ctx.deps.add(open);ctx.owners.add(d.path);note('generic-type-instantiation',ctx);
      if(ctx.parameters)return concrete;
      const cache=key(d.path,d.name)+'\0'+ident;
      if(!done.has(cache))done.set(cache,{...concrete,path:d.path,name:ident,instanceOf:d.name,arguments:signature,
        rust:'crate::public_types::'+wireModuleId(d.path)+'::'+ident,targetRust:concrete.rust,code:'pub type '+ident+' = '+concrete.rust+';',
        line:open.line,domains:argDomains,deps:[open,...argDeps],owners:[...argOwners],methods:[...argMethods],markers:[...argMarkers],proofs:['concrete-template-alias']});
      const alias=done.get(cache);ctx.deps.add(alias);return {...concrete,rust:alias.rust};
    }
    proof(!ctx.parameters);
    genericStack.add(d);
    try{
      const r=build(d,{ident,env,signature,argDeps,argOwners,argDomains,argMethods,argMarkers});ctx.deps.add(r);ctx.owners.add(d.path);note('generic-type-instantiation',ctx);
      return {rust:r.rust,shape:r.shape,frozen:frozen(r),stringType:r.stringType,literalDomain:r.literalDomain,domain:r.domain,stringAccess:r.stringAccess,fields:r.fields,nominal:r.nominal};
    }finally{genericStack.delete(d);}
  }
  function dictionary(path,t,ctx){
    const global=(n,name)=>plainRef(n)&&n.typeName.text===name&&!g.file(path).locals.has(name)&&!ctx.env?.has(name);
    let source=t,readonly=false;
    if(global(t,'Readonly')&&t.typeArguments?.length===1){source=t.typeArguments[0];readonly=true;}
    let element,required=[];
    if(global(source,'Record')&&source.typeArguments?.length===2&&source.typeArguments[0].kind===K.StringKeyword)element=source.typeArguments[1];
    if((ts.isTypeLiteralNode(source)||ts.isInterfaceDeclaration(source))&&!source.heritageClauses){
      const indices=source.members.filter(ts.isIndexSignatureDeclaration);
      if(indices.length===1){
        const sig=indices[0];proof(sig.parameters.length===1&&sig.parameters[0].type?.kind===K.StringKeyword&&!sig.modifiers?.some(m=>m.kind!==K.ReadonlyKeyword));
        element=sig.type;readonly||=!!sig.modifiers?.length;
        required=source.members.filter(m=>m!==sig).map(m=>{
          proof(readonly&&ts.isPropertySignature(m)&&m.type&&plainField(m.name)&&!m.questionToken&&!m.initializer&&
            (source!==t||m.modifiers?.length===1&&m.modifiers[0].kind===K.ReadonlyKeyword));
          // Widening an index type to include a more specific named member
          // would lose its constraint. Require precisely the same declaration.
          proof(m.type.getText()===element.getText());return m.name.text;
        });
        proof(new Set(required).size===required.length);
      }
    }
    if(!element)return;
    const v=behind(()=>lower(path,element,ctx));note('string-keyed-dictionary',ctx);
    const map='super::'+(readonly?'ReadonlyDictionary':'Dictionary')+'<'+v.rust+'>';
    if(!required.length)return {rust:map,shape:'dictionary'};
    const name='Q_'+ctx.name+'_'+ctx.next.id++,p=parametersIn(ctx,[v.rust]);
    const keys=required.map(s=>'matches!(d.get_own(&['+units(s).join(',')+']),super::MaybeMissing::Present(_))').join(' && ');
    ctx.enums.push('#[derive(Clone)] pub struct '+name+p.definition+'('+map+');\nimpl'+p.definition+' '+name+p.application+' {\n'+
      '    pub fn try_from_dictionary(d:&'+map+')->Option<Self>{('+keys+').then(||Self(d.clone()))}\n'+
      '    pub fn dictionary(&self)->'+map+'{self.0.clone()}\n'+
      '    pub fn get_own(&self,key:&[u16])->super::MaybeMissing<'+v.rust+'>{self.0.get_own(key)}\n'+
      '    pub fn same_object(&self,other:&Self)->bool{self.0.same_object(&other.0)}\n}');
    note('named-index-properties',ctx);
    return {rust:'crate::public_types::'+wireModuleId(ctx.path)+'::'+name+p.application,shape:'dictionary'};
  }
  function lower(path,t,ctx){
    proof(t);
    if(plainRef(t)&&!t.typeArguments&&ctx.env?.has(t.typeName.text))return ctx.env.get(t.typeName.text);
    if(ts.isFunctionTypeNode(t)){
      const array=n=>plainRef(n)&&['Array','ReadonlyArray'].includes(n.typeName.text)&&!g.file(path).locals.has(n.typeName.text)&&!ctx.env?.has(n.typeName.text);
      const result=callableType(t,n=>behind(()=>lower(path,n,ctx)),array);
      note('synchronous-call-signature',ctx);return result;
    }
    if(t.kind===K.NeverKeyword)return {rust:'std::convert::Infallible',shape:'never'};
    if(t.kind===K.UnknownKeyword)return {rust:'super::Unknown',shape:'opaque'};
    if(t.kind===K.BigIntKeyword)return {rust:'super::ExactBigInt',shape:'scalar'};
    const num=numberLiteral(t);if(num)return {rust:'super::LiteralNumber<'+num.bits+'>',shape:'scalar'};
    const index=dictionary(path,t,ctx);if(index)return index;
    if(primitiveUnion(t))return {rust:'super::JsonPrimitive',shape:'scalar'};
    if(ts.isTypeLiteralNode(t))return nestedRecord(path,t,ctx);
    if(ts.isIntersectionTypeNode(t)){
      const shapes=products(path,t,ctx);
      return shapes.length===1?nestedRecord(path,shapes[0],ctx):dataUnion(path,ts.factory.createUnionTypeNode(shapes),ctx);
    }
    if(ts.isLiteralTypeNode(t)&&[K.TrueKeyword,K.FalseKeyword].includes(t.literal.kind))
      return {rust:'crate::wire::LiteralBool<'+(t.literal.kind===K.TrueKeyword)+'>',shape:'scalar'};
    if(ts.isParenthesizedTypeNode(t))return lower(path,t.type,ctx);
    const value=({[K.StringKeyword]:'crate::wire::WireText',[K.NumberKeyword]:'f64',[K.BooleanKeyword]:'bool',[K.UndefinedKeyword]:'super::Undefined'})[t.kind];
    if(value||nil(t))return {rust:value??'super::Null',shape:'scalar'};
    if(ts.isUnionTypeNode(t)){
      const rest=t.types.filter(x=>x.kind!==K.UndefinedKeyword&&!nil(x));
      if(rest.length&&rest.length!==t.types.length){
        if(ctx.parameters)proof(!rest.some(x=>plainRef(x)&&ctx.env?.get(x.typeName.text)?.shape==='parameter'));
        let r=rest.length===1?lower(path,rest[0],ctx):dataUnion(path,ts.factory.createUnionTypeNode(rest),ctx);
        if(t.types.some(nil))r=optional(r,'Nullable');
        if(t.types.some(x=>x.kind===K.UndefinedKeyword))r=optional(r,'MaybeUndefined');
        return r;
      }
      return dataUnion(path,t,ctx);
    }
    if(ts.isTypeQueryNode(t)&&ts.isIdentifier(t.exprName)&&!t.typeArguments){
      const {v,x}=constInitializer(path,t.exprName.text,ctx.owners);
      const value=numberLiteral(ts.factory.createLiteralTypeNode(x));
      if(value){proof(!v.type||numberLiteral(v.type)?.bits===value.bits);note('constant-singleton-type',ctx);return {rust:'super::LiteralNumber<'+value.bits+'>',shape:'scalar'};}
      if([K.TrueKeyword,K.FalseKeyword].includes(x.kind)){
        proof(!v.type||ts.isLiteralTypeNode(v.type)&&v.type.literal.kind===x.kind);
        note('constant-singleton-type',ctx);return {rust:'crate::wire::LiteralBool<'+(x.kind===K.TrueKeyword)+'>',shape:'scalar'};
      }
    }
    if(ts.isIndexedAccessTypeNode(t)&&t.indexType.kind===K.NumberKeyword)return finite(path,t,ctx,'const-tuple-elements');
    if(ts.isTypeQueryNode(t)||ts.isLiteralTypeNode(t))return finite(path,t,ctx,'finite-domain');
    let readonly=ts.isTypeOperatorNode(t)&&t.operator===K.ReadonlyKeyword;
    if(readonly){proof(ts.isArrayTypeNode(t.type));t=t.type;}
    let arr=ts.isArrayTypeNode(t)?t.elementType:undefined;
    if(plainRef(t)&&['Array','ReadonlyArray'].includes(t.typeName.text)&&!g.file(path).locals.has(t.typeName.text)&&!ctx.env?.has(t.typeName.text)&&t.typeArguments?.length===1){arr=t.typeArguments[0];readonly=t.typeName.text==='ReadonlyArray';}
    if(arr){const item=behind(()=>lower(path,arr,ctx));return {rust:'super::'+(readonly?'ReadonlyArray':'NativeArray')+'<'+item.rust+'>',shape:'array',frozen:frozen(item)&&'super::FrozenArray<'+frozen(item)+'>'};}
    if(ts.isIndexedAccessTypeNode(t)&&plainRef(t.objectType)&&!t.objectType.typeArguments&&ts.isLiteralTypeNode(t.indexType)&&ts.isStringLiteral(t.indexType.literal)){
      proof(!ctx.env?.has(t.objectType.typeName.text));const owner=g.safe(g.at(path,t.objectType.typeName.text)),s=owner.node;
      proof(ts.isInterfaceDeclaration(s)&&!s.typeParameters&&!s.heritageClauses);
      const matches=s.members.filter(n=>ts.isPropertySignature(n)&&plainField(n.name)&&n.name.text===t.indexType.literal.text);
      proof(matches.length===1);const m=matches[0];
      // A projection may itself reference the containing alias. Keep a
      // separate field stack since the owner need not be emitted.
      const key=owner.path+'\0'+owner.name+'\0'+m.name.text;
      proof(!ctx.projections.has(key));ctx.projections.add(key);
      try{let result=lower(owner.path,m.type,{...ctx,env:undefined});if(m.questionToken&&result.shape!=='MaybeUndefined')result=optional(result,'MaybeUndefined');ctx.owners.add(owner.path);note('indexed-field',ctx);return result;}
      finally{ctx.projections.delete(key);}
    }
    proof(ts.isTypeReferenceNode(t));
    if(plainRef(t)&&['Pick','Omit','Readonly'].includes(t.typeName.text)&&!g.file(path).locals.has(t.typeName.text)&&!ctx.env?.has(t.typeName.text))return recordView(path,t,ctx);
    const d=resolved(path,t.typeName,ctx);
    if(t.typeArguments?.length!==1&&d.node.typeParameters)return specialize(path,t,d,ctx);
    if(t.typeArguments){
      proof(t.typeArguments.length===1);
      const arg=t.typeArguments[0];
      if(ts.isLiteralTypeNode(arg)&&ts.isStringLiteral(arg.literal)){
        let family;
        try{family=nominalFamily(g,d);}catch(e){if(e!==unrepresented)throw e;}
        if(family){
          const id=key(family.family,arg.literal.text);
          let marker=canonical.get(id);
          if(!marker){
            const digest=createHash('sha256').update(Buffer.from(id,'utf16le')).digest('hex');
            const name='B_'+digest;ctx.markers.add(name);marker='super::'+name;
          }
          family.owners.forEach(p=>ctx.owners.add(p));note('unique-symbol-brand',ctx);
          return {rust:'crate::brand::Branded'+family.primitive+'<'+marker+'>',shape:'scalar',stringType:family.primitive==='String',nominal:{family:family.family,primitive:family.primitive,label:arg.literal.text,marker:marker.replace('super::','crate::public_types::')}};
        }
      }
      let r;
      try{r=readProtocol(g,d);}catch(e){if(e!==unrepresented)throw e;return specialize(path,t,d,ctx);}
      const out=lower(path,arg,ctx);
      for(const owner of r.owners)ctx.owners.add(owner);
      ctx.methods.add(r.method);note('live-readonly-snapshot',ctx);
      return {rust:'super::Reader<super::M_'+r.method+', '+proof(frozen(out))+'>',shape:'capability'};
    }
    const result=build(d);ctx.deps.add(result);ctx.owners.add(d.path);if(result.pending)note('recursive-record-reference',ctx);
    return {rust:result.rust,shape:result.shape,frozen:frozen(result),stringType:result.stringType,literalDomain:result.literalDomain,domain:result.domain,stringAccess:result.stringAccess,fields:result.fields,nominal:result.nominal};
  }
  function record(path,s,ctx,nested){
    const inherited=[];let parent=productBases.get(s);
    const heritage=s.heritageClauses?.length===1&&s.heritageClauses[0].types.length===1&&s.heritageClauses[0].types[0];
    if(heritage&&heritage.typeArguments){
      proof(s.heritageClauses[0].token===K.ExtendsKeyword&&ts.isIdentifier(heritage.expression));
      const d=resolved(path,heritage.expression,ctx);proof(ts.isInterfaceDeclaration(d.node));
      parent=specialize(path,heritage,d,ctx);proof(parent.shape==='record'&&parent.fields);
      note('generic-interface-inheritance',ctx);
    }
    function members(owner,node,seen,env){
      proof(!seen.has(node));const next=new Set(seen).add(node);
      for(const h of node.heritageClauses??[]){
        proof(h.token===K.ExtendsKeyword);
        for(const t of h.types){
          proof(ts.isIdentifier(t.expression)&&!t.typeArguments);
          const base=g.safe(g.at(owner,t.expression.text));proof(ts.isInterfaceDeclaration(base.node)&&!base.node.typeParameters);
          ctx.owners.add(base.path);note('interface-inheritance',ctx);
          members(base.path,base.node,next,undefined);
        }
      }
      inherited.push(...node.members.map(m=>({owner,m,env})));
    }
    if(parent)inherited.push(...s.members.map(m=>({owner:path,m,env:ctx.env})));
    else members(path,s,new Set(),ctx.env);
    const fields=[...(parent?.fields??[])],names=new Set(fields.map(f=>f.name));
    proof(fields.length||inherited.length);
    for(const {owner,m,env}of inherited){
      proof(ts.isPropertySignature(m)&&plainField(m.name)&&m.type&&!m.initializer&&!m.modifiers?.some(k=>k.kind!==K.ReadonlyKeyword));
      const n=m.name.text;
      const t=behind(()=>lower(owner,m.type,{...ctx,env})),id='f_'+(plain(n)?n:'u_'+escapeId(n));
      if(names.has(n)){
        const prior=fields.find(f=>f.name===n),rust=m.questionToken?'super::MaybeMissing<'+t.rust+'>':t.rust;
        proof(prior.rust===rust&&prior.optional===!!m.questionToken&&prior.readonly===!!m.modifiers?.length);
        continue;
      }
      names.add(n);proof(!fields.some(f=>f.id===id));
      fields.push({name:n,id,domain:t.domain,stringAccess:t.stringAccess,optional:!!m.questionToken,readonly:!!m.modifiers?.length,rust:m.questionToken?'super::MaybeMissing<'+t.rust+'>':t.rust,shape:t.shape,frozen:frozen(t)&&(m.questionToken?'super::MaybeMissing<'+frozen(t)+'>':frozen(t))});
    }
    return recordOutput(fields,ctx,nested,parent);
  }
  function recordOutput(fields,ctx,nested,parent){
    const name=nested??'T_'+ctx.name,data=nested?'B_'+nested:'D_'+ctx.name,snapshot=nested?'Z_'+nested:'F_'+ctx.name;
    const args=k=>fields.map(f=>f.id+': '+f[k]).join(', ');
    const namesList=fields.map(f=>f.id).join(', ');
    const baseFields=new Set(parent?.fields.map(f=>f.name)),own=fields.filter(f=>!baseFields.has(f.name));
    const storage=parent?'    base: '+parent.rust+',':'    identity: std::rc::Rc<()>,';
    const init=parent?'base: <'+parent.rust+'>::new('+parent.fields.map(f=>f.id).join(', ')+')':'identity: std::rc::Rc::new(())';
    const newFields=[init,...own.map(f=>f.id)].join(', ');
    const emittedFields=(k,parts=fields)=>parts.map(f=>'    '+f.id+': '+f[k]+',').join('\n');
    const p=parametersIn(ctx,fields.map(f=>f.rust)),z=parametersIn(ctx,fields.map(f=>f.frozen));
    const lines=[
      'struct '+data+p.definition+' {\n'+storage+'\n'+emittedFields('rust',own)+'\n}',
      '#[derive(Clone)] pub struct '+name+p.definition+'(std::rc::Rc<std::cell::RefCell<'+data+p.application+'>>);',
      'impl'+p.definition+' '+name+p.application+' {',
      '    pub fn new('+args('rust')+')->Self{Self(std::rc::Rc::new(std::cell::RefCell::new('+data+'{'+newFields+'})))}',
      '    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}',
      parent?'    pub fn as_base(&self)->'+parent.rust+' { self.0.borrow().base.clone() }':'',
      '    pub fn object_identity(&self)->std::rc::Rc<()> { '+(parent?'self.as_base().object_identity()':'self.0.borrow().identity.clone()')+' }',
      ...fields.map(f=>{const base=baseFields.has(f.name);
        return '    pub fn '+f.id+'(&self)->'+f.rust+'{'+(base?'self.as_base().'+f.id+'()':'self.0.borrow().'+f.id+'.clone()')+'}'+(f.readonly?'':'\n    pub fn set_'+f.id+'(&self,value:'+f.rust+'){'+(base?'self.as_base().set_'+f.id+'(value)':'self.0.borrow_mut().'+f.id+'=value')+';}');}),
      '}',
    ];
    const freezable=fields.every(f=>f.frozen);
    if(freezable)lines.push('pub struct '+snapshot+z.definition+' {\n'+emittedFields('frozen')+'\n}', 'impl'+z.definition+' '+snapshot+z.application+' {',
      '    pub fn new('+args('frozen')+')->Self{Self{'+namesList+'}}',
      ...fields.map(f=>'    pub fn '+f.id+'(&self)->&'+f.frozen+'{&self.'+f.id+'}'),'}');
    return {code:lines.join('\n'),shape:'record',typeArgs:p.application,frozen:freezable?'super::Snapshot<'+'crate::public_types::'+wireModuleId(ctx.path)+'::'+snapshot+z.application+'>':undefined,fields};
  }
  function build(d,instance){
    proof(d&&typeDecl(d.node)&&plain(d.name));const base=key(d.path,d.name),k=instance?base+'\0'+instance.ident:base,prior=known.get(k);
    if(prior)return prior;
    if(done.has(k))return done.get(k);
    if(active.has(k)){
      const shape=ts.isInterfaceDeclaration(d.node)?d.node:d.node.type;
      proof(!instance&&refDepth>active.get(k)&&shape&&(ts.isInterfaceDeclaration(shape)||ts.isTypeLiteralNode(shape))&&!shape.members.some(ts.isIndexSignatureDeclaration));
      return {rust:localType(d.path,d.name),shape:'record',pending:k};
    }
    proof(!unsupported.has(k));active.set(k,refDepth);
    try{
      const s=g.safe(d).node;proof(!s.modifiers?.some(m=>m.kind!==K.ExportKeyword));
      const open=!instance&&s.typeParameters?openParameters(s):undefined;
      const ctx={path:d.path,name:instance?.ident??d.name,parameters:open?.parameters,env:instance?.env??open?.env,next:{id:0},enums:[],domains:new Map(instance?.argDomains),methods:new Set(instance?.argMethods),markers:new Set(instance?.argMarkers),deps:new Set(instance?.argDeps),owners:new Set(instance?.argOwners),proofs:new Set(),projections:new Set()};
      let result;
      const family=!instance&&tryJsonFamily(g,d),map=!family&&(ts.isInterfaceDeclaration(s)||ts.isTypeLiteralNode(s.type))&&dictionary(d.path,ts.isInterfaceDeclaration(s)?s:s.type,ctx);
      if(family||map){const v=family||map;proof(!open);for(const p of v.paths??[])ctx.owners.add(p);if(family)note('recursive-json-family',ctx);result={rust:v.rust,shape:v.shape,code:'pub type '+(instance?.ident??'T_'+d.name)+' = '+v.rust+';'};}
      else if(ts.isInterfaceDeclaration(s)||ts.isTypeLiteralNode(s.type))result=record(d.path,ts.isInterfaceDeclaration(s)?s:s.type,ctx,instance?.ident);
      else {const t=lower(d.path,s.type,ctx);const form=parametersIn(ctx,[t.rust]);
        const id=instance?.ident??'T_'+d.name;
        let code='pub type '+id+' = '+t.rust+';';
        if(open){
          const witness='A_'+d.name,resolve='Y_'+d.name;
          code='pub struct '+witness+form.definition+'(std::marker::PhantomData<fn()->('+form.used.map(p=>p.rust).join(', ')+',)>);\n'+
            'pub trait '+resolve+' { type Output; }\nimpl'+form.definition+' '+resolve+' for '+witness+form.application+' {type Output='+t.rust+';}\n'+
            'pub type '+id+form.application+' = <'+witness+form.application+' as '+resolve+'>::Output;';
        }
        result={...t,typeArgs:form.application,code};}
      if(open){proof(result.typeArgs==='<'+open.parameters.map(p=>p.rust).join(', ')+'>');ctx.proofs.add('public-generic-template');}
      const item={...result,publicDeclaration:!instance&&isPublic(s),targetRust:result.rust,...(open?{parameters:open.parameters}:{}),path:d.path,name:instance?.ident??d.name,...(instance?{instanceOf:d.name,arguments:instance.signature}:{}),rust:instance?'crate::public_types::'+wireModuleId(d.path)+'::'+instance.ident:localType(d.path,d.name),line:g.file(d.path).tree.getLineAndCharacterOfPosition(s.getStart()).line+1,
        domains:ctx.domains,code:[...ctx.enums,result.code].join('\n\n'),deps:[...ctx.deps],owners:[...ctx.owners],methods:[...ctx.methods],markers:[...ctx.markers],proofs:[...ctx.proofs]};
      done.set(k,item);return item;
    }catch(e){if(e===unrepresented)unsupported.add(k);throw e;}finally{active.delete(k);}
  }
  function compile(path){
    const i=g.file(path),f=i.tree,values=runtime.get(path),items=[],publics=[],valueExports=[],forwards=[],owners=new Set();
    proof(ts.isExternalModule(f)&&!f.isDeclarationFile&&!f.parseDiagnostics.length);
    for(const s of f.statements){
      if(ts.isEmptyStatement(s))continue;
      if(ts.isImportDeclaration(s)){proof(s.importClause?.isTypeOnly&&!s.attributes);continue;}
      if(ts.isExportDeclaration(s)){
        const list=s.exportClause;
        proof(!s.attributes&&(!list||ts.isNamedExports(list))&&
          (s.isTypeOnly||!s.moduleSpecifier&&list&&list.elements.every(e=>e.isTypeOnly)));
        const dest=s.moduleSpecifier&&proof(pinnedModule(sources,packages,s.moduleSpecifier.text,path));
        if(dest)owners.add(dest);
        if(list)for(const e of list.elements)forwards.push({node:e,name:e.name.text});
        else for(const n of g.exportNames(proof(dest)))if(n!=='default')forwards.push({node:s,name:n,star:true});
        continue;
      }
      if(typeDecl(s)){
        proof(!s.modifiers?.some(m=>m.kind!==K.ExportKeyword));
        if(isPublic(s)){
          const d=g.safe(g.at(path,s.name.text));proof(d.node===s);
          const r=build(d);items.push(r);publics.push({name:d.name,rust:r.rust,domain:r.domain,stringAccess:r.stringAccess,local:!!r.path,line:f.getLineAndCharacterOfPosition(s.getStart()).line+1});
        }
        continue;
      }
      if(ts.isFunctionDeclaration(s)||ts.isVariableStatement(s)){
        proof(values);
        const declarations=ts.isVariableStatement(s)?s.declarationList.declarations:[s];
        for(const d of declarations){const v=values.get(d.name?.text);proof(v);if(v.pub)valueExports.push(v);}
        continue;
      }
      throw unrepresented;
    }
    const exposed=new Set(publics.map(p=>p.name));
    for(const fwd of forwards){
      const n=fwd.name;proof(plain(n));
      if(fwd.star&&i.exports.has(n))continue; // an explicit export takes precedence
      const d=g.safe(g.exported(path,n));proof(typeDecl(d.node)&&!g.exported(path,n,'value'));
      if(i.bindings.type.has(n))proof(g.at(path,n)===d); // avoid replacing a different local Rust declaration
      if(exposed.has(n)){proof(fwd.star);continue;}exposed.add(n);
      const r=build(d);items.push(r);
      for(const p of g.trace(path,n))if(p!==path)owners.add(p);
      publics.push({name:n,rust:r.rust,domain:r.domain,stringAccess:r.stringAccess,local:r.path===path&&d.name===n,forwarded:true,origin:d.path,original:d.name,
        line:f.getLineAndCharacterOfPosition(fwd.node.getStart()).line+1});
    }
    proof(publics.length&&publics.some(p=>p.forwarded||!existing.has(key(path,p.name))));
    return {items,publics,valueExports,owners};
  }
  for(const path of candidates.keys()){
    if(!eligible.has(path)||!sources.has(path))continue;
    const s=sources.get(path).toString('utf8');
    if(!/\bexport\s+(?:interface|type|\{)/.test(s))continue;
    try{roots.set(path,compile(path));}
    catch(e){if(e!==unrepresented)throw e;reasons.unrepresented=(reasons.unrepresented??0)+1;}
  }
  function complete(item,seen=new Set()){
    if(item.pending){const resolved=done.get(item.pending);return !!resolved&&complete(resolved,seen);}
    if(seen.has(item))return true;seen.add(item);return (item.deps??[]).every(d=>complete(d,seen));
  }
  for(const [p,r] of roots)if(!r.items.every(item=>complete(item))){roots.delete(p);reasons.unrepresented=(reasons.unrepresented??0)+1;}
  function module(path){
    if(!modules.has(path))modules.set(path,{whole:roots.has(path),types:[],values:[],pieces:new Map(),dependencies:new Set(),methods:new Set(),markers:new Set()});
    return modules.get(path);
  }
  const seen=new Set(),domains=new Map();
  function include(item){
    if(item.pending)return include(done.get(item.pending));
    if(!item.path||seen.has(item))return;seen.add(item);
    const m=module(item.path);m.pieces.set(item.name,item.code);for(const [id,pool] of item.domains)domains.set(id,pool);
    m.types.push({name:item.name,rust:item.rust,line:item.line,publicDeclaration:!!item.publicDeclaration,shape:item.shape,targetRust:item.targetRust,nominal:item.nominal,domain:item.domain,stringAccess:item.stringAccess,proofs:item.proofs,fields:item.fields,...(item.parameters?{parameters:item.parameters}:{}),...(item.instanceOf?{instanceOf:item.instanceOf,arguments:item.arguments}:{})});
    for(const p of item.owners)if(p!==item.path)m.dependencies.add(p);
    for(const method of item.methods)m.methods.add(method);for(const marker of item.markers)m.markers.add(marker);
    for(const d of item.deps)include(d);
  }
  // A TS module can have a complete type declaration beside an unported
  // value initializer or service. Publish only source-owned declarations
  // whose entire native type dependency component closed. They have no role
  // in deciding whether the module's runtime or public surface is complete.
  for(const path of candidates.keys()){
    if(roots.has(path)||!eligible.has(path)||!sources.has(path))continue;
    const file=g.file(path).tree;
    if(!ts.isExternalModule(file)||file.isDeclarationFile||file.parseDiagnostics.length)continue;
    for(const statement of file.statements){
      if(ts.isExportDeclaration(statement)&&!statement.attributes&&statement.exportClause&&ts.isNamedExports(statement.exportClause)){
        for(const spec of statement.exportClause.elements){
          const name=spec.name.text;
          if(!(statement.isTypeOnly||spec.isTypeOnly)||!plain(name)||existing.has(key(path,name)))continue;
          try{
            const owner=g.safe(g.exported(path,name));proof(typeDecl(owner.node)&&!g.exported(path,name,'runtime'));
            if(g.file(path).bindings.type.has(name))proof(g.at(path,name)===owner);
            const item=build(owner);proof(complete(item));include(item);
            const m=module(path);
            if(m.pieces.has(name))continue;
            m.pieces.set(name,'pub use '+item.rust+' as T_'+name+';');
            m.types.push({name,rust:item.rust,origin:owner.path,original:owner.name,forwarded:true,publicDeclaration:true,
              domain:item.domain,stringAccess:item.stringAccess,proofs:['type-re-export'],line:file.getLineAndCharacterOfPosition(spec.getStart()).line+1});
            for(const p of g.trace(path,name))if(p!==path)m.dependencies.add(p);
          }catch(e){if(e!==unrepresented)throw e;}
        }
        continue;
      }
      if(!typeDecl(statement)||!isPublic(statement)||!plain(statement.name?.text)||
         statement.modifiers.some(m=>m.kind!==K.ExportKeyword)||existing.has(key(path,statement.name.text)))continue;
      try{
        const owner=g.safe(g.exported(path,statement.name.text));proof(owner.path===path&&owner.node===statement);
        const item=build(owner);if(complete(item))include(item);
      }catch(e){if(e!==unrepresented)throw e;}
    }
  }
  for(const [path,r]of roots){
    const m=module(path);r.items.forEach(include);for(const p of r.owners)m.dependencies.add(p);
    for(const p of r.publics)if(!p.local){m.pieces.set(p.name,'pub use '+p.rust+' as T_'+p.name+';');m.types.push({...p,proofs:[p.forwarded?'type-re-export':'existing-owner']});}
    for(const v of r.valueExports){m.values.push(v);m.pieces.set('\0'+v.symbol,'pub use '+v.rust+' as '+v.symbol+';');}
  }
  const methods=new Set(),markers=new Set();
  for(const m of modules.values()){
    m.code=['#![allow(non_snake_case,non_camel_case_types,dead_code)]',...m.pieces.values(),''].join('\n\n');
    for(const n of m.methods)methods.add(n);for(const n of m.markers)markers.add(n);delete m.markers;m.dependencies=[...m.dependencies].sort();delete m.pieces;delete m.methods;
  }
  const genericStrings=[...modules.values()].some(m=>m.types.some(t=>t.parameters?.some(p=>p.bound==='string')));
  const additional=genericStrings?stringSupport([...known.values()].filter(t=>t.stringAccess==='as_str').map(t=>t.rust),[...domains.keys()],((registries.branded?.length??0)>0||markers.size>0)):'';
  const sourceDigests=new Map();
  for(const [p,m] of modules)for(const dep of [p,...m.dependencies])sourceDigests.set(dep,digest(dep));
  if(genericStrings)for(const v of known.values())if(v.stringAccess==='as_str')for(const p of v.owners)sourceDigests.set(p,digest(p));
  const bodyTypes=new Map(known);
  for(const item of seen)if(!item.instanceOf)bodyTypes.set(key(item.path,item.name),item);
  for(const v of bodyTypes.values())for(const p of v.owners??[])if(sources.has(p))sourceDigests.set(p,digest(p));
  return {modules,sourceDigests,bodyTypes,support:publicTypeSupport(methods,markers,domains)+additional,methods:[...methods].sort(),markers:[...markers].sort(),coverage:{whole:roots.size,emitted:modules.size,...reasons}};
}

