import ts from 'typescript';
import {proof,unrepresented} from './public-type-graph.mjs';
const K=ts.SyntaxKind;
const parent=t=>ts.isParenthesizedTypeNode(t)?parent(t.type):t;
const named=t=>ts.isTypeReferenceNode(t)&&!t.typeArguments;
const nil=t=>ts.isLiteralTypeNode(t)&&t.literal.kind===K.NullKeyword;
const primitiveTags=new Map([[K.BooleanKeyword,'bool'],[K.NumberKeyword,'number'],[K.StringKeyword,'text']]);
export function primitiveUnion(t){
  if(!ts.isUnionTypeNode(t))return false;
  const kinds=new Set(t.types.map(x=>nil(x)?'null':primitiveTags.get(x.kind)));
  return kinds.size===4&&!kinds.has(undefined);
}
export function jsonFamily(graph,owner){
  const visited=new Set();const paths=new Set();
  function resolve(path,x){x=parent(x);proof(named(x));const d=graph.safe(graph.qualified(path,x.typeName));for(const p of graph.traceQualified(path,x.typeName))paths.add(p);return d;}
  function object(d){
    const s=d.node;proof(ts.isInterfaceDeclaration(s)&&!s.typeParameters&&!s.heritageClauses&&s.members.length===1);
    const [sig]=s.members;proof(ts.isIndexSignatureDeclaration(sig)&&sig.modifiers?.length===1&&sig.modifiers[0].kind===K.ReadonlyKeyword&&
      sig.parameters.length===1&&sig.parameters[0].type?.kind===K.StringKeyword&&sig.type);
    return resolve(d.path,sig.type);
  }
  function value(d){
    const n=d.node;proof(ts.isTypeAliasDeclaration(n)&&!n.typeParameters&&ts.isUnionTypeNode(n.type)&&n.type.types.length===3);
    proof(!visited.has(d));visited.add(d);let prim,obj,arr;
    for(const part of n.type.types){
      const t=parent(part);
      if(ts.isTypeOperatorNode(t)){
        proof(!arr&&t.operator===K.ReadonlyKeyword&&ts.isArrayTypeNode(t.type)&&resolve(d.path,t.type.elementType)===d);arr=true;continue;
      }
      const sub=resolve(d.path,t);
      if(ts.isTypeAliasDeclaration(sub.node)&&!sub.node.typeParameters&&primitiveUnion(sub.node.type)){proof(!prim);prim=sub;}
      else {proof(!obj&&object(sub)===d);obj=sub;}
    }
    proof(prim&&arr&&obj);return obj;
  }
  if(ts.isInterfaceDeclaration(owner.node)){const v=object(owner);proof(value(v)===owner);return {rust:'super::ReadonlyDictionary<super::RecursiveValue>',shape:'dictionary',paths};}
  value(owner);return {rust:'super::RecursiveValue',shape:'union',paths};
}
function inlineJsonFamily(graph,owner){
  const s=graph.safe(owner).node;
  proof(ts.isTypeAliasDeclaration(s)&&!s.typeParameters&&ts.isUnionTypeNode(s.type));
  const atoms=new Set(),paths=new Set();
  let array,object;
  function self(t){t=parent(t);proof(named(t)&&graph.safe(graph.qualified(owner.path,t.typeName))===owner);
    for(const p of graph.traceQualified(owner.path,t.typeName))paths.add(p);
  }
  for(const part of s.type.types){
    const t=parent(part);
    if(nil(t)||primitiveTags.has(t.kind)){atoms.add(nil(t)?'null':primitiveTags.get(t.kind));continue;}
    const ro=ts.isTypeOperatorNode(t)&&t.operator===K.ReadonlyKeyword,arr=ro?t.type:t;
    if(ts.isArrayTypeNode(arr)){proof(array===undefined);self(arr.elementType);array=ro;continue;}
    proof(object===undefined&&ts.isTypeLiteralNode(t)&&t.members.length===1);
    const index=t.members[0];proof(ts.isIndexSignatureDeclaration(index)&&index.type&&index.parameters.length===1&&
      index.parameters[0].type?.kind===K.StringKeyword&&!index.modifiers?.some(m=>m.kind!==K.ReadonlyKeyword));
    self(index.type);object=!!index.modifiers?.length;
  }
  proof(atoms.size===4&&array!==undefined&&object!==undefined);
  const type=array?(object?'RecursiveValue':'ReadonlyArrayJson'):(object?'ReadonlyObjectJson':'MutableJson');
  return {rust:'super::'+type,shape:'union',paths};
}
export function tryJsonFamily(g,d){
  for(const read of [jsonFamily,inlineJsonFamily]){
    try{return read(g,d);}catch(e){if(e!==unrepresented)throw e;}
  }
}
export const dictionarySupport=`#[derive(Clone,Debug)] pub enum JsonPrimitive { Null, Boolean(bool), Number(f64), Text(crate::wire::WireText) }
#[derive(Clone)] pub enum RecursiveValue { Primitive(JsonPrimitive), Array(ReadonlyArray<RecursiveValue>), Object(ReadonlyDictionary<RecursiveValue>) }
${[['MutableJson','NativeArray','Dictionary'],['ReadonlyArrayJson','ReadonlyArray','Dictionary'],['ReadonlyObjectJson','NativeArray','ReadonlyDictionary']].map(([name,array,dict])=>
  '#[derive(Clone)] pub enum '+name+' { Primitive(JsonPrimitive), Array('+array+'<'+name+'>), Object('+dict+'<'+name+'>) }').join('\n')}
pub struct Dictionary<T>(Rc<std::cell::RefCell<Vec<(crate::wire::WireText,T)>>>);
pub struct ReadonlyDictionary<T>(Rc<std::cell::RefCell<Vec<(crate::wire::WireText,T)>>>);
impl<T> Clone for Dictionary<T>{fn clone(&self)->Self{Self(self.0.clone())}}
impl<T> Clone for ReadonlyDictionary<T>{fn clone(&self)->Self{Self(self.0.clone())}}
impl<T> Dictionary<T>{
 pub fn new()->Self{Self(Rc::new(std::cell::RefCell::new(Vec::new())))}
 pub fn readonly(&self)->ReadonlyDictionary<T>{ReadonlyDictionary(self.0.clone())}
 pub fn set(&self,key:crate::wire::WireText,value:T){let mut rows=self.0.borrow_mut();if let Some(existing)=rows.iter_mut().find(|r|r.0==key){existing.1=value}else{rows.push((key,value))}}
 pub fn delete(&self,key:&[u16])->bool{let mut rows=self.0.borrow_mut();if let Some(i)=rows.iter().position(|r|r.0.0==key){rows.remove(i);true}else{false}}
 pub fn same_object(&self,other:&Self)->bool{Rc::ptr_eq(&self.0,&other.0)}
}
impl<T:Clone> Dictionary<T>{pub fn get_own(&self,key:&[u16])->MaybeMissing<T>{self.readonly().get_own(key)}}
impl<T> ReadonlyDictionary<T>{
 pub fn same_object(&self,other:&Self)->bool{Rc::ptr_eq(&self.0,&other.0)}
 pub fn keys(&self)->Vec<crate::wire::WireText>{
  fn index(k:&[u16])->Option<u32>{if k.is_empty()||k.len()>1&&k[0]==48{return None}let mut n=0u32;for &c in k{let digit=c.checked_sub(48)?;if digit>9{return None}n=n.checked_mul(10)?.checked_add(u32::from(digit))?} (n<u32::MAX).then_some(n)}
  let mut keys:Vec<_>=self.0.borrow().iter().map(|r|r.0.clone()).collect();keys.sort_by_key(|k|index(&k.0).unwrap_or(u32::MAX));keys
 }
}
impl<T:Clone> ReadonlyDictionary<T>{pub fn get_own(&self,key:&[u16])->MaybeMissing<T>{self.0.borrow().iter().find(|r|r.0.0==key).map_or(MaybeMissing::Missing,|r|MaybeMissing::Present(r.1.clone()))}}
`;

export function numberLiteral(t){
  if(!ts.isLiteralTypeNode(t))return;
  const x=t.literal;
  const n=ts.isNumericLiteral(x)?Number(x.text):ts.isPrefixUnaryExpression(x)&&x.operator===K.MinusToken&&ts.isNumericLiteral(x.operand)?-Number(x.operand.text):undefined;
  if(!Number.isFinite(n))return;const b=Buffer.alloc(8);b.writeDoubleBE(n===0?0:n);return {number:n,bits:'0x'+b.toString('hex')};
}
export const opaqueSupport=`#[derive(Clone,Copy,Debug)] pub struct LiteralNumber<const BITS:u64>(f64);
impl<const BITS:u64> LiteralNumber<BITS>{pub fn new(x:f64)->Option<Self>{(x==f64::from_bits(BITS)).then_some(Self(x))}pub fn value(self)->f64{self.0}}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct ExactBigInt{negative:bool,limbs:Rc<[u32]>}
impl ExactBigInt{pub fn new(negative:bool,mut limbs:Vec<u32>)->Self{while limbs.last()==Some(&0){limbs.pop();}Self{negative:negative&&!limbs.is_empty(),limbs:limbs.into()}}pub fn parts(&self)->(bool,&[u32]){(self.negative,&self.limbs)}}
#[derive(Clone)] pub enum Unknown {Undefined,Null,Boolean(bool),Number(f64),Text(crate::wire::WireText),BigInt(ExactBigInt),Symbol(Rc<()>),Object(Rc<dyn std::any::Any>),Function(Rc<dyn std::any::Any>)}
impl Unknown {pub fn same_value(&self,other:&Self)->bool{use self::Unknown::*;match(self,other){
 (Undefined,Undefined)|(Null,Null)=>true,(Boolean(a),Boolean(b))=>a==b,(Number(a),Number(b))=>a.to_bits()==b.to_bits()||a.is_nan()&&b.is_nan(),
 (Text(a),Text(b))=>a==b,(BigInt(a),BigInt(b))=>a==b,(Symbol(a),Symbol(b))=>Rc::ptr_eq(a,b),
 (Object(a),Object(b))|(Function(a),Function(b))=>Rc::ptr_eq(a,b),_=>false}}}
`;
