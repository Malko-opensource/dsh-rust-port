// Type-level representation of a synchronous JavaScript call. The callback
// implementation comes from the caller that owns it. No Host API is invented.
import ts from 'typescript';
import {proof} from './public-type-graph.mjs';

const K=ts.SyntaxKind;
export function callableType(node,lower,globalArray){
  proof(ts.isFunctionTypeNode(node)&&!node.typeParameters&&node.type);
  let receiver='super::Unknown',tail='Vec<super::Unknown>',hasOptional=false;
  const required=[],optional=[],names=new Set();
  for(const [i,p]of node.parameters.entries()){
    proof(ts.isIdentifier(p.name)&&!names.has(p.name.text)&&p.type&&!p.initializer&&!p.modifiers);
    names.add(p.name.text);
    if(p.name.text==='this'){
      proof(!i&&!p.questionToken&&!p.dotDotDotToken);
      receiver=p.type.kind===K.VoidKeyword?'super::Undefined':lower(p.type).rust;
    }else if(p.dotDotDotToken){
      proof(i===node.parameters.length-1&&!p.questionToken);
      let t=p.type;
      if(ts.isTypeOperatorNode(t)){proof(t.operator===K.ReadonlyKeyword&&ts.isArrayTypeNode(t.type));t=t.type;}
      const item=ts.isArrayTypeNode(t)?t.elementType:globalArray(t)&&t.typeArguments?.length===1?t.typeArguments[0]:undefined;
      tail='Vec<'+lower(proof(item)).rust+'>';
    }else if(p.questionToken){
      hasOptional=true;const v=lower(p.type);
      // An unconstrained open parameter could itself include undefined.
      // Specialize that signature before choosing the optional carrier.
      proof(v.shape!=='parameter');
      const carriesUndefined=v.shape==='MaybeUndefined'||v.shape==='opaque'||p.type.kind===K.UndefinedKeyword;
      optional.push(carriesUndefined?v.rust:'super::MaybeUndefined<'+v.rust+'>');
    }else{
      proof(!hasOptional);required.push(lower(p.type).rust);
    }
  }
  // Missing ends the argument list. A supplied undefined still has a slot,
  // and an omitted optional cannot have another argument following it.
  for(const t of optional.reverse())tail='super::OptionalArgument<'+t+', '+tail+'>';
  const tuple='('+required.map(t=>t+',').join(' ')+')';
  const result=node.type.kind===K.VoidKeyword?'super::IgnoredReturn':lower(node.type).rust;
  return {rust:'super::NativeCallable<'+[receiver,tuple,tail,result].join(', ')+'>',shape:'callable'};
}

export const callableSupport=`
#[derive(Clone)]
pub enum OptionalArgument<T, Tail> {
    Omitted,
    Supplied(T, Tail),
}

// A JS callback typed () => void may return any JS value. Preserve it so
// adapters can discard it or observe it under the appropriate calling type.
#[derive(Clone)]
pub struct IgnoredReturn(pub Unknown);
impl IgnoredReturn {
    pub fn undefined() -> Self { Self(Unknown::Undefined) }
}

pub struct NativeCallable<This, Args, Tail, Out> {
    invoke: Rc<dyn Fn(This, Args, Tail) -> Result<Out, Unknown>>,
}
impl<This, Args, Tail, Out> Clone for NativeCallable<This, Args, Tail, Out> {
    fn clone(&self) -> Self { Self { invoke: self.invoke.clone() } }
}
impl<This, Args, Tail, Out> NativeCallable<This, Args, Tail, Out> {
    pub fn bind(f: impl Fn(This, Args, Tail) -> Result<Out, Unknown> + 'static) -> Self {
        Self { invoke: Rc::new(f) }
    }
    pub fn call(&self, receiver: This, arguments: Args, tail: Tail) -> Result<Out, Unknown> {
        (self.invoke)(receiver, arguments, tail)
    }
    pub fn same_reference(&self, other: &Self) -> bool { Rc::ptr_eq(&self.invoke, &other.invoke) }
}
`;
