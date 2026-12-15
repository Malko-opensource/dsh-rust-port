use std::rc::Rc;
use std::marker::PhantomData;
#[derive(Debug, Clone, PartialEq)] pub enum MaybeMissing<T> { Missing, Present(T) }
#[derive(Debug, Clone, PartialEq)] pub enum MaybeUndefined<T> { Undefined, Value(T) }
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct Undefined;
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct Null;
pub type Nullable<T> = Option<T>;
pub struct Snapshot<T>(Rc<T>);
impl<T> Clone for Snapshot<T> { fn clone(&self)->Self{Self(self.0.clone())} }
impl<T> Snapshot<T> { pub fn freeze(value:T)->Self{Self(Rc::new(value))} pub fn as_value(&self)->&T{&self.0} pub fn same_snapshot(&self,other:&Self)->bool{Rc::ptr_eq(&self.0,&other.0)} }
pub struct NativeArray<T>(Rc<std::cell::RefCell<Vec<MaybeMissing<T>>>>);
pub struct ReadonlyArray<T>(Rc<std::cell::RefCell<Vec<MaybeMissing<T>>>>);
impl<T> Clone for NativeArray<T>{fn clone(&self)->Self{Self(self.0.clone())}}
impl<T> Clone for ReadonlyArray<T>{fn clone(&self)->Self{Self(self.0.clone())}}
impl<T> NativeArray<T>{pub fn new(slots:Vec<MaybeMissing<T>>)->Self{Self(Rc::new(std::cell::RefCell::new(slots)))} pub fn readonly(&self)->ReadonlyArray<T>{ReadonlyArray(self.0.clone())} pub fn replace_slots(&self,slots:Vec<MaybeMissing<T>>){*self.0.borrow_mut()=slots} pub fn same_array(&self,other:&Self)->bool{Rc::ptr_eq(&self.0,&other.0)}}
impl<T> ReadonlyArray<T>{pub fn new(slots:Vec<MaybeMissing<T>>)->Self{NativeArray::new(slots).readonly()} pub fn same_array(&self,other:&Self)->bool{Rc::ptr_eq(&self.0,&other.0)}}
impl<T:Clone> NativeArray<T>{pub fn slots(&self)->Vec<MaybeMissing<T>>{self.0.borrow().clone()}}
impl<T:Clone> ReadonlyArray<T>{pub fn slots(&self)->Vec<MaybeMissing<T>>{self.0.borrow().clone()}}
impl<T:Clone> NativeArray<T>{pub fn slot_length(&self)->usize{self.0.borrow().len()}pub fn slot(&self,i:usize)->MaybeMissing<T>{self.0.borrow().get(i).cloned().unwrap_or(MaybeMissing::Missing)}}
impl<T:Clone> ReadonlyArray<T>{pub fn slot_length(&self)->usize{self.0.borrow().len()}pub fn slot(&self,i:usize)->MaybeMissing<T>{self.0.borrow().get(i).cloned().unwrap_or(MaybeMissing::Missing)}}
pub type FrozenArray<T> = Snapshot<Vec<MaybeMissing<T>>>;
#[derive(Clone,Debug)] pub enum JsonPrimitive { Null, Boolean(bool), Number(f64), Text(crate::wire::WireText) }
#[derive(Clone)] pub enum RecursiveValue { Primitive(JsonPrimitive), Array(ReadonlyArray<RecursiveValue>), Object(ReadonlyDictionary<RecursiveValue>) }
#[derive(Clone)] pub enum MutableJson { Primitive(JsonPrimitive), Array(NativeArray<MutableJson>), Object(Dictionary<MutableJson>) }
#[derive(Clone)] pub enum ReadonlyArrayJson { Primitive(JsonPrimitive), Array(ReadonlyArray<ReadonlyArrayJson>), Object(Dictionary<ReadonlyArrayJson>) }
#[derive(Clone)] pub enum ReadonlyObjectJson { Primitive(JsonPrimitive), Array(NativeArray<ReadonlyObjectJson>), Object(ReadonlyDictionary<ReadonlyObjectJson>) }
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

#[derive(Clone,Copy,Debug)] pub struct LiteralNumber<const BITS:u64>(f64);
impl<const BITS:u64> LiteralNumber<BITS>{pub fn new(x:f64)->Option<Self>{(x==f64::from_bits(BITS)).then_some(Self(x))}pub fn value(self)->f64{self.0}}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct ExactBigInt{negative:bool,limbs:Rc<[u32]>}
impl ExactBigInt{pub fn new(negative:bool,mut limbs:Vec<u32>)->Self{while limbs.last()==Some(&0){limbs.pop();}Self{negative:negative&&!limbs.is_empty(),limbs:limbs.into()}}pub fn parts(&self)->(bool,&[u32]){(self.negative,&self.limbs)}}
#[derive(Clone)] pub enum Unknown {Undefined,Null,Boolean(bool),Number(f64),Text(crate::wire::WireText),BigInt(ExactBigInt),Symbol(Rc<()>),Object(Rc<dyn std::any::Any>),Function(Rc<dyn std::any::Any>)}
impl Unknown {pub fn same_value(&self,other:&Self)->bool{use self::Unknown::*;match(self,other){
 (Undefined,Undefined)|(Null,Null)=>true,(Boolean(a),Boolean(b))=>a==b,(Number(a),Number(b))=>a.to_bits()==b.to_bits()||a.is_nan()&&b.is_nan(),
 (Text(a),Text(b))=>a==b,(BigInt(a),BigInt(b))=>a==b,(Symbol(a),Symbol(b))=>Rc::ptr_eq(a,b),
 (Object(a),Object(b))|(Function(a),Function(b))=>Rc::ptr_eq(a,b),_=>false}}}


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

pub type Thrown = Rc<dyn std::any::Any>;
pub struct Reader<M,T> { observe: Rc<dyn Fn()->Result<T,Thrown>>, marker: PhantomData<fn()->M> }
impl<M,T> Clone for Reader<M,T> { fn clone(&self)->Self{Self{observe:self.observe.clone(),marker:PhantomData}} }
impl<M,T> Reader<M,T> { pub fn bind(f:impl Fn()->Result<T,Thrown> + 'static)->Self{Self{observe:Rc::new(f),marker:PhantomData}} pub fn same_reference(&self,other:&Self)->bool{Rc::ptr_eq(&self.observe,&other.observe)} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_00290997253be5c614f54ca1d8e2a3ee06fd42d2ed026e2e2b77562d605a6c56 { V0 }
impl S_00290997253be5c614f54ca1d8e2a3ee06fd42d2ed026e2e2b77562d605a6c56 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,111,117,114,99,101,47,97,112,112,101,110,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_0088886e451f496cab59126f8a951a71d6edc5fba5c5cbe2766c1103402a4571 { V0, V1 }
impl S_0088886e451f496cab59126f8a951a71d6edc5fba5c5cbe2766c1103402a4571 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,111,110,110,101,99,116,105,111,110],Self::V1 => &[100,101,112,108,111,121,109,101,110,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_00a94bbb378c55cfc08dc90750684663b979f7e0b7bce8158e91cdead820a190 { V0, V1, V2, V3 }
impl S_00a94bbb378c55cfc08dc90750684663b979f7e0b7bce8158e91cdead820a190 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[112,114,111,103,114,101,115,115],Self::V1 => &[114,101,103,105,115,116,101,114,101,100],Self::V2 => &[114,101,109,111,118,101,100],Self::V3 => &[115,116,111,112,112,105,110,103]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}if value==Self::V3.units(){return Some(Self::V3);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_01595815d6d6376c3ac71fce6d62ae9af0edbe588694f9eee07cf38d6f27fa30 { V0, V1, V2, V3, V4, V5, V6 }
impl S_01595815d6d6376c3ac71fce6d62ae9af0edbe588694f9eee07cf38d6f27fa30 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[97,117,116,104,111,114,105,122,101,100],Self::V1 => &[99,97,110,99,101,108,108,101,100],Self::V2 => &[99,111,109,109,105,116,116,105,110,103],Self::V3 => &[101,120,99,104,97,110,103,105,110,103],Self::V4 => &[102,97,105,108,101,100],Self::V5 => &[115,116,97,114,116,105,110,103],Self::V6 => &[119,97,105,116,105,110,103,45,98,114,111,119,115,101,114]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}if value==Self::V3.units(){return Some(Self::V3);}if value==Self::V4.units(){return Some(Self::V4);}if value==Self::V5.units(){return Some(Self::V5);}if value==Self::V6.units(){return Some(Self::V6);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_01d59b3863fc0edd62d83aba841bb95e17851fb1bedffd6cf40738cd618c46e3 { V0 }
impl S_01d59b3863fc0edd62d83aba841bb95e17851fb1bedffd6cf40738cd618c46e3 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[112,117,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_03414a06b8cf657f6b1b4a220690030decf899eebf8963c55a2f4531ea1e3294 { V0 }
impl S_03414a06b8cf657f6b1b4a220690030decf899eebf8963c55a2f4531ea1e3294 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[97,114,116,105,102,97,99,116,115]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_0434cecca099a1f697e432788ac5704fe8b8165557b3c57bc5ba7d81df517df1 { V0 }
impl S_0434cecca099a1f697e432788ac5704fe8b8165557b3c57bc5ba7d81df517df1 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[97,100,100,45,115,104,97,114,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_04ea3d989069b90038955749a5cb4a52d83887b7451d32c466fd358c96b0c5d5 { V0 }
impl S_04ea3d989069b90038955749a5cb4a52d83887b7451d32c466fd358c96b0c5d5 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,104,117,116,100,111,119,110]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_05ecbee5e5f632b1049242669cf9cbd711d71c65d1fdfaca8a89794919293432 { V0 }
impl S_05ecbee5e5f632b1049242669cf9cbd711d71c65d1fdfaca8a89794919293432 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,97,108,108,45,102,117,110,99,116,105,111,110]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_07a40ef197f50cc87e21c1578d427ba3b77ee48463ea33fb2f4e46579c662707 { V0, V1 }
impl S_07a40ef197f50cc87e21c1578d427ba3b77ee48463ea33fb2f4e46579c662707 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,117,114,114,101,110,116],Self::V1 => &[109,105,103,114,97,116,105,111,110,45,114,101,113,117,105,114,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_07c8d8892461f433b712eedd21261ddd99d56b27b1ef8eb101a51aef5e8dc66c { V0 }
impl S_07c8d8892461f433b712eedd21261ddd99d56b27b1ef8eb101a51aef5e8dc66c { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[103,114,97,110,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_09249cdcf298d0a82544479d25b03416802842ba939e227ac3b17c3085b87855 { V0 }
impl S_09249cdcf298d0a82544479d25b03416802842ba939e227ac3b17c3085b87855 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[103,114,97,112,104]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_0c0369ae6ab2cd01b262d7628bcc1ab3370a33319c6c502a23b169ae06416e57 { V0 }
impl S_0c0369ae6ab2cd01b262d7628bcc1ab3370a33319c6c502a23b169ae06416e57 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,108,105,101,110,116,45,115,111,117,114,99,101,115,47,114,101,115,112,111,110,115,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_0c2661614ad6a5d49ced80affab5b823669fbdde336cbf8423fb20cc6f038693 { V0 }
impl S_0c2661614ad6a5d49ced80affab5b823669fbdde336cbf8423fb20cc6f038693 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[119,97,105,116,105,110,103,45,99,114,101,100,101,110,116,105,97,108,115]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_0e69218921788e976304db5d8ee0dc40c36aa108e513d17b4f765ade0f221b80 { V0 }
impl S_0e69218921788e976304db5d8ee0dc40c36aa108e513d17b4f765ade0f221b80 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,111,110,115,111,108,101,45,97,112,105]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_0e7bfe86a1a0c764824d2477b95dc0becf8a87bd0f8e4b6f1043c8eebe909d2b { V0 }
impl S_0e7bfe86a1a0c764824d2477b95dc0becf8a87bd0f8e4b6f1043c8eebe909d2b { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,111,117,114,99,101,47,114,101,106,101,99,116,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_0f1189b9d4c740ee674b4610b58d9ad63bc610db5bf287c0932214165fa85a3a { V0 }
impl S_0f1189b9d4c740ee674b4610b58d9ad63bc610db5bf287c0932214165fa85a3a { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,104,97,114,101,100,45,116,101,120,116,117,114,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_0ffb4529398778a8df845ac901e5f4c7611e9d745e478f1786b5018d2a9eaff2 { V0, V1, V2 }
impl S_0ffb4529398778a8df845ac901e5f4c7611e9d745e478f1786b5018d2a9eaff2 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,111,110,116,101,120,116],Self::V1 => &[113,117,101,117,101,100],Self::V2 => &[115,116,101,101,114,105,110,103]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_10ff8b1f314d7166223db6f747cd094659e0a30cea06091fd91af4c5def686d8 { V0, V1, V2 }
impl S_10ff8b1f314d7166223db6f747cd094659e0a30cea06091fd91af4c5def686d8 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[105,100,108,101],Self::V1 => &[105,110,112,117,116,45,114,101,113,117,105,114,101,100],Self::V2 => &[116,105,109,101,111,117,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_11a284de0f4237f455acbaec748b07c1b8f7d217ba6497d5ab98b234fc0d9033 { V0 }
impl S_11a284de0f4237f455acbaec748b07c1b8f7d217ba6497d5ab98b234fc0d9033 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[113,117,101,114,121,47,114,101,113,117,101,115,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_127525194534f003e679fef7d33e828b3d4e1a57489a7d9b96b4560264e1d0a2 { V0, V1, V2 }
impl S_127525194534f003e679fef7d33e828b3d4e1a57489a7d9b96b4560264e1d0a2 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[103,97,118,101,45,117,112],Self::V1 => &[114,101,99,111,110,110,101,99,116,45,100,105,115,97,98,108,101,100],Self::V2 => &[117,110,99,108,111,115,101,100,45,103,101,110,101,114,97,116,105,111,110]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_141f13e8507367689214fe54726101c8924c80c11d9b74b86597c2d493037259 { V0, V1 }
impl S_141f13e8507367689214fe54726101c8924c80c11d9b74b86597c2d493037259 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[100,105,114,101,99,116],Self::V1 => &[114,101,108,97,121]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_14326ea7da476dc64b91a376e851d9f14e7e5c1bc61841f15043cb56aa326aa6 { V0 }
impl S_14326ea7da476dc64b91a376e851d9f14e7e5c1bc61841f15043cb56aa326aa6 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,108,105,101,110,116,45,114,117,110,116,105,109,101,47,115,101,115,115,105,111,110,45,99,108,111,115,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_14443a6ed91e90acb8b28f1c3ef08ca77d4db61ddd9a887ae1bfcde55c74cfa7 { V0 }
impl S_14443a6ed91e90acb8b28f1c3ef08ca77d4db61ddd9a887ae1bfcde55c74cfa7 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,111,117,114,99,101,47,97,99,99,101,112,116,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_144a604d9d11d9b92208992014bd4971fefc0a79609ba84b2da763095c68166a { V0 }
impl S_144a604d9d11d9b92208992014bd4971fefc0a79609ba84b2da763095c68166a { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[98,97,100,103,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_15cb565d9848a40222aeb7485c54fefea80a446a24432af460b5310e03907105 { V0 }
impl S_15cb565d9848a40222aeb7485c54fefea80a446a24432af460b5310e03907105 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,108,105,101,110,116,45,115,111,117,114,99,101,115,47,115,101,115,115,105,111,110,45,99,108,111,115,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_15e94290d3a3a091e411926d53b40f6cb7849e735d64392da1db57e7922b8a4c { V0, V1, V2, V3, V4 }
impl S_15e94290d3a3a091e411926d53b40f6cb7849e735d64392da1db57e7922b8a4c { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[97,99,116,105,118,101],Self::V1 => &[102,97,105,108,101,100],Self::V2 => &[108,111,97,100,105,110,103],Self::V3 => &[112,101,110,100,105,110,103],Self::V4 => &[117,110,108,111,97,100,105,110,103]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}if value==Self::V3.units(){return Some(Self::V3);}if value==Self::V4.units(){return Some(Self::V4);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_1985b88c83d9bfb64df06a3e055d6a028573902da180fc2033d11c8508ea42f7 { V0 }
impl S_1985b88c83d9bfb64df06a3e055d6a028573902da180fc2033d11c8508ea42f7 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[105,103,110,111,114,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_199d99aec85eb428931d1fea815ab3c103b778f0c1ebd7f5dd76a11dc79307cf { V0 }
impl S_199d99aec85eb428931d1fea815ab3c103b778f0c1ebd7f5dd76a11dc79307cf { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,111,110,100,105,116,105,111,110,97,108]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_1a51210139a23a515a4ad6ba0266e861efa027a195918aa38963f42d02623c82 { V0, V1, V2, V3, V4 }
impl S_1a51210139a23a515a4ad6ba0266e861efa027a195918aa38963f42d02623c82 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[105,110,116,101,114,110,97,108,45,101,114,114,111,114],Self::V1 => &[105,110,118,97,108,105,100,45,114,101,113,117,101,115,116],Self::V2 => &[108,111,97,100,45,102,97,105,108,101,100],Self::V3 => &[114,101,115,117,108,116,45,116,111,111,45,108,97,114,103,101],Self::V4 => &[115,99,114,105,112,116,45,110,111,116,45,102,111,117,110,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}if value==Self::V3.units(){return Some(Self::V3);}if value==Self::V4.units(){return Some(Self::V4);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_1c9448e108d3aa3501b64441d3b74d2ccf6eb51d291968a9730a28015136607b { V0 }
impl S_1c9448e108d3aa3501b64441d3b74d2ccf6eb51d291968a9730a28015136607b { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,104,97,114,101,45,114,112,99,45,114,101,115]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_21fe9e67644c47e5b4ada921072592c8c39db9b498ceb8ee0f4f3e94a3353a0e { V0, V1 }
impl S_21fe9e67644c47e5b4ada921072592c8c39db9b498ceb8ee0f4f3e94a3353a0e { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[97,115,99],Self::V1 => &[100,101,115,99]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_22f314aa77184bd6a8fb87ba95f23c997e394aa48b9ce5045ccb3bd8411e57db { V0, V1, V2, V3 }
impl S_22f314aa77184bd6a8fb87ba95f23c997e394aa48b9ce5045ccb3bd8411e57db { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,108,111,115,105,110,103],Self::V1 => &[110,111,116,45,108,105,118,101,45,114,111,111,116],Self::V2 => &[117,110,97,118,97,105,108,97,98,108,101],Self::V3 => &[117,110,107,110,111,119,110]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}if value==Self::V3.units(){return Some(Self::V3);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_2302daa5f27cb059fe6e9630c61e797ce92eaa51707b82f1b85811f7da881052 { V0, V1, V2 }
impl S_2302daa5f27cb059fe6e9630c61e797ce92eaa51707b82f1b85811f7da881052 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,111,109,112,108,101,116,101,100],Self::V1 => &[105,110,95,112,114,111,103,114,101,115,115],Self::V2 => &[112,101,110,100,105,110,103]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_239accc2e94555fea1796437aff0202e33857c145755ea50aef3c5b0490b6436 { V0 }
impl S_239accc2e94555fea1796437aff0202e33857c145755ea50aef3c5b0490b6436 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,108,105,101,110,116,45,115,111,117,114,99,101,115]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_23d06567909fc29950f57befe8b0a4a9d9ca1f629b2c926957dbae4a45f68f8e { V0 }
impl S_23d06567909fc29950f57befe8b0a4a9d9ca1f629b2c926957dbae4a45f68f8e { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[105,100,108,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_240b6fb3ffd8981de9dd8a9a78717e2dc468a0e86efdf16cca4693529947f3a7 { V0 }
impl S_240b6fb3ffd8981de9dd8a9a78717e2dc468a0e86efdf16cca4693529947f3a7 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[112,117,98,108,105,115,104,101,100,45,116,97,103,45,112,101,110,100,105,110,103]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_251e522e8632403865df012a23c334215d0509644ee370ec8e1f56e1041bdf5c { V0, V1, V2, V3, V4, V5 }
impl S_251e522e8632403865df012a23c334215d0509644ee370ec8e1f56e1041bdf5c { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,108,105,101,110,116,45,99,111,110,116,101,120,116],Self::V1 => &[104,111,115,116,45,99,111,110,116,101,120,116],Self::V2 => &[108,111,99,97,108],Self::V3 => &[108,111,111,107,117,112],Self::V4 => &[114,101,109,111,116,101],Self::V5 => &[114,101,115,111,117,114,99,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}if value==Self::V3.units(){return Some(Self::V3);}if value==Self::V4.units(){return Some(Self::V4);}if value==Self::V5.units(){return Some(Self::V5);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_26b87a435764a3d5b49e5e9ddf7aa21efca856c55e3b6ab7f110717a398afb67 { V0, V1, V2 }
impl S_26b87a435764a3d5b49e5e9ddf7aa21efca856c55e3b6ab7f110717a398afb67 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[97,99,99,111,117,110,116],Self::V1 => &[97,112,105,45,107,101,121],Self::V2 => &[97,117,116,111]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_2896d6d827f8713be7bfd57793c69a5276db86dce6571ddf7482457b43b03c97 { V0, V1, V2, V3, V4, V5, V6, V7, V8 }
impl S_2896d6d827f8713be7bfd57793c69a5276db86dce6571ddf7482457b43b03c97 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[97,99,99,101,115,115,111,114],Self::V1 => &[98,105,103,105,110,116],Self::V2 => &[98,111,111,108,101,97,110],Self::V3 => &[102,117,110,99,116,105,111,110],Self::V4 => &[110,117,109,98,101,114],Self::V5 => &[111,98,106,101,99,116],Self::V6 => &[115,116,114,105,110,103],Self::V7 => &[115,121,109,98,111,108],Self::V8 => &[117,110,100,101,102,105,110,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}if value==Self::V3.units(){return Some(Self::V3);}if value==Self::V4.units(){return Some(Self::V4);}if value==Self::V5.units(){return Some(Self::V5);}if value==Self::V6.units(){return Some(Self::V6);}if value==Self::V7.units(){return Some(Self::V7);}if value==Self::V8.units(){return Some(Self::V8);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_28f4e6c3bf14f62507edc84f200b27d90ce58d07ad0caf7f9db4a7979a02f678 { V0 }
impl S_28f4e6c3bf14f62507edc84f200b27d90ce58d07ad0caf7f9db4a7979a02f678 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,104,101,108,108,45,115,105,103,110,97,108]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_2924b5fc5d1908f8d544bddbf19dabc6fef0f7830efe9f43ed34edab45e8cac4 { V0, V1, V2, V3 }
impl S_2924b5fc5d1908f8d544bddbf19dabc6fef0f7830efe9f43ed34edab45e8cac4 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[97,117,116,104,111,114,105,122,101,100],Self::V1 => &[110,111,116,45,105,110,115,116,97,108,108,101,100],Self::V2 => &[117,110,97,117,116,104,111,114,105,122,101,100],Self::V3 => &[117,110,99,104,101,99,107,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}if value==Self::V3.units(){return Some(Self::V3);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_29b337fb7b6d539bfe65f5dfcf4c99f6b1d15cbe7cba9d2c809ba1c6b15298c6 { V0 }
impl S_29b337fb7b6d539bfe65f5dfcf4c99f6b1d15cbe7cba9d2c809ba1c6b15298c6 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[114,101,115,117,108,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_2a09fbcefd4fc79fc7bd7dc9e4066b924e35d14793ba2537398478b9aeee5357 { V0 }
impl S_2a09fbcefd4fc79fc7bd7dc9e4066b924e35d14793ba2537398478b9aeee5357 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[114,101,109,111,118,101,45,115,104,97,114,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_2aa7ada81c8d15fb8671e98e48efbd3012ac1f259b272d66c043ba41c34f105b { V0 }
impl S_2aa7ada81c8d15fb8671e98e48efbd3012ac1f259b272d66c043ba41c34f105b { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,114,101,100,101,110,116,105,97,108,115,45,114,101,106,101,99,116,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_2fb70f23625ad88e76461e00f38596be87302ac7dd0f8c3fe2b22f6861dea9c3 { V0, V1, V2, V3, V4, V5, V6 }
impl S_2fb70f23625ad88e76461e00f38596be87302ac7dd0f8c3fe2b22f6861dea9c3 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[110,111,116,45,102,111,117,110,100],Self::V1 => &[114,97,116,101,45,108,105,109,105,116,101,100],Self::V2 => &[115,116,97,108,101],Self::V3 => &[116,111,111,45,108,97,114,103,101],Self::V4 => &[117,110,97,117,116,104,101,110,116,105,99,97,116,101,100],Self::V5 => &[117,110,97,118,97,105,108,97,98,108,101],Self::V6 => &[117,110,115,117,112,112,111,114,116,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}if value==Self::V3.units(){return Some(Self::V3);}if value==Self::V4.units(){return Some(Self::V4);}if value==Self::V5.units(){return Some(Self::V5);}if value==Self::V6.units(){return Some(Self::V6);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_30e744ee0f3879d4038b3c2c1e4c9306b2fe31bd725fe6b1582cc93dcf6233fe { V0, V1 }
impl S_30e744ee0f3879d4038b3c2c1e4c9306b2fe31bd725fe6b1582cc93dcf6233fe { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[97,115,115,105,115,116,97,110,116],Self::V1 => &[117,115,101,114]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_32fe42bfaceb7a1c8788a162e1cbbb70f21109c386756338b84252cbd7d520bb { V0 }
impl S_32fe42bfaceb7a1c8788a162e1cbbb70f21109c386756338b84252cbd7d520bb { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,116,97,116,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_3591ae8f796be8f4c6e1f7f257fd3d0486161162bbc8b1a3ad34f16d7ddfda60 { V0 }
impl S_3591ae8f796be8f4c6e1f7f257fd3d0486161162bbc8b1a3ad34f16d7ddfda60 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,108,105,101,110,116,45,114,117,110,116,105,109,101,47,99,97,110,99,101,108]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_35dc5016ab6e8f18718ead70039ec87ad560c5a73e5dec9aa1fdb6c76ab4a584 { V0 }
impl S_35dc5016ab6e8f18718ead70039ec87ad560c5a73e5dec9aa1fdb6c76ab4a584 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[100,101,110,121]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_364ca4ac8f95f074b620c1389bd500c0fc3186cb8a9255beca2b62348b697170 { V0, V1, V2, V3, V4 }
impl S_364ca4ac8f95f074b620c1389bd500c0fc3186cb8a9255beca2b62348b697170 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[97,108,108,111,119],Self::V1 => &[97,112,112,114,111,118,101],Self::V2 => &[97,115,107],Self::V3 => &[98,108,111,99,107],Self::V4 => &[100,101,110,121]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}if value==Self::V3.units(){return Some(Self::V3);}if value==Self::V4.units(){return Some(Self::V4);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_368316c0faa377772e1916a20541b2a6fbdef3a05ea65d1d7145f9f026f15567 { V0, V1, V2, V3 }
impl S_368316c0faa377772e1916a20541b2a6fbdef3a05ea65d1d7145f9f026f15567 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,97,110,99,101,108,108,101,100],Self::V1 => &[101,110,100,101,100],Self::V2 => &[102,97,105,108,101,100],Self::V3 => &[111,112,101,110]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}if value==Self::V3.units(){return Some(Self::V3);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_36b135492f2a3090c5327a80340db5af63e0a4133e722a06eda51f20287075e9 { V0 }
impl S_36b135492f2a3090c5327a80340db5af63e0a4133e722a06eda51f20287075e9 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,101,116,116,108,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_3822cdb10597068fca1042801fe7e7bd2ba99925335e38e33d05b01033190bad { V0 }
impl S_3822cdb10597068fca1042801fe7e7bd2ba99925335e38e33d05b01033190bad { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,111,117,114,99,101,47,97,112,112,101,110,100,45,97,99,107,110,111,119,108,101,100,103,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_396d53fd8af63409410071f4d321cfa22ced882eec24f337a081314c60afd870 { V0 }
impl S_396d53fd8af63409410071f4d321cfa22ced882eec24f337a081314c60afd870 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[102,97,108,108,98,97,99,107]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_3a130b6ff9d6bb786470d822676beeffc47da192a3753f50f8b9304ee90e2ebf { V0 }
impl S_3a130b6ff9d6bb786470d822676beeffc47da192a3753f50f8b9304ee90e2ebf { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[117,110,107,110,111,119,110,45,112,108,117,103,105,110]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_3b040c1d5e0f721b0c261edf7061ec4d1371619a07ba350e8ec50a02b709ee4d { V0, V1 }
impl S_3b040c1d5e0f721b0c261edf7061ec4d1371619a07ba350e8ec50a02b709ee4d { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[109,97,110,97,103,101,114,45,99,111,110,102,105,114,109,101,100],Self::V1 => &[112,114,111,98,101,45,97,118,97,105,108,97,98,108,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_3c30bd1985bb04a647c0536ba1d659dfaf2f56e7df08ce04ee4450472a539b1d { V0 }
impl S_3c30bd1985bb04a647c0536ba1d659dfaf2f56e7df08ce04ee4450472a539b1d { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[97,115,107]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_3c564a42ab4d2438023e1b2fd97df6511a07d648c2961295290926efa532b313 { V0 }
impl S_3c564a42ab4d2438023e1b2fd97df6511a07d648c2961295290926efa532b313 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[114,101,115,117,109,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_3d65797516aae4fa4b6bd897fae855fe57f2daee02cebe8f5b4f09f05e4a7269 { V0 }
impl S_3d65797516aae4fa4b6bd897fae855fe57f2daee02cebe8f5b4f09f05e4a7269 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,104,101,108,108,45,111,117,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_3f409d4f11de145c412a50a718009df79ff885a07bfe4f2fa701ddf33b2c9165 { V0 }
impl S_3f409d4f11de145c412a50a718009df79ff885a07bfe4f2fa701ddf33b2c9165 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[112,105,112,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_3fcae673c2d91c41922ef3fb283b023a5ae0db92cd0e1dc0ede58a5c65c96022 { V0 }
impl S_3fcae673c2d91c41922ef3fb283b023a5ae0db92cd0e1dc0ede58a5c65c96022 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[98,114,101,97,107,112,111,105,110,116,45,114,101,115,111,108,118,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b { V0 }
impl S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[116,101,120,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_42a1174ca55409b9a076ce52df3737e117d648ef23780afcadb77fe3502aef9d { V0, V1 }
impl S_42a1174ca55409b9a076ce52df3737e117d648ef23780afcadb77fe3502aef9d { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[118,105,101,119],Self::V1 => &[119,114,105,116,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_42f574d98821e8d90cdcfc8102b610aaf0a5ab47abacfbc8c0d4dce500030eef { V0 }
impl S_42f574d98821e8d90cdcfc8102b610aaf0a5ab47abacfbc8c0d4dce500030eef { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,116,111,112,112,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_4567f6c6243f53174247b064a157bd5bf4ccc60e84d5adbf718a0b94f1f110f2 { V0 }
impl S_4567f6c6243f53174247b064a157bd5bf4ccc60e84d5adbf718a0b94f1f110f2 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[114,101,118,111,107,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_46bd23d9c8fbf8c0cdc582cc5ae3fe8454d17dd72d86400de04f81b949f2ee03 { V0, V1 }
impl S_46bd23d9c8fbf8c0cdc582cc5ae3fe8454d17dd72d86400de04f81b949f2ee03 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[101,110],Self::V1 => &[122,104]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_49b82cda5c3c5a2691a3a9691634dc663399ca9cfc8d9f30ade9f7b991bb9de9 { V0 }
impl S_49b82cda5c3c5a2691a3a9691634dc663399ca9cfc8d9f30ade9f7b991bb9de9 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[117,110,115,117,112,112,111,114,116,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_4a132c4321de4c3e6de08428779b3c857fde108406e6881c9250237e650647a3 { V0 }
impl S_4a132c4321de4c3e6de08428779b3c857fde108406e6881c9250237e650647a3 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[101,118,101,110,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_4d81e68418f14b77bf71a2399ffdd7799ef849dbf2366d526c7556a1971262f3 { V0 }
impl S_4d81e68418f14b77bf71a2399ffdd7799ef849dbf2366d526c7556a1971262f3 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[114,101,106,101,99,116,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_4e286c0bd9e208be39219b3cf3f1639a3409df79fcafc4f9c1554543350b2dd0 { V0, V1 }
impl S_4e286c0bd9e208be39219b3cf3f1639a3409df79fcafc4f9c1554543350b2dd0 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[65,98,111,118,101,80,114,111,109,112,116],Self::V1 => &[80,97,110,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_4f2a91df1674ac67599f9835f2d43b0ca94e1e769f6a666ce448ae07ac1d94f7 { V0 }
impl S_4f2a91df1674ac67599f9835f2d43b0ca94e1e769f6a666ce448ae07ac1d94f7 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,97,108,108]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_4fcf6e2a75a822963e449a80b8ec2462d668eefcc4a6173cf1bce5ae79c1b664 { V0, V1 }
impl S_4fcf6e2a75a822963e449a80b8ec2462d668eefcc4a6173cf1bce5ae79c1b664 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[103,114,111,117,112],Self::V1 => &[105,110,99,108,117,100,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_5116883a52e62e68d14066354e727b6da3145e75986715581e98b173ce6ba124 { V0 }
impl S_5116883a52e62e68d14066354e727b6da3145e75986715581e98b173ce6ba124 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,104,97,114,101,45,114,112,99,45,114,101,115,112,111,110,115,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_533293e0e6ab23117765b4d96614f3f192f7340ffe02f365e24b65997f5bab32 { V0 }
impl S_533293e0e6ab23117765b4d96614f3f192f7340ffe02f365e24b65997f5bab32 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,108,105,101,110,116,45,99,111,110,115,111,108,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_58c160a12ec830590b33f1ea125fc6e36b7a710c8dd76ca80a8275d7a57df0ee { V0 }
impl S_58c160a12ec830590b33f1ea125fc6e36b7a710c8dd76ca80a8275d7a57df0ee { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[114,101,100,105,114,101,99,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_58dd63f9c3254dcbe99b3ea088a5d404b203ca9c72274deab8e09efb5dbd83f1 { V0, V1, V2, V3 }
impl S_58dd63f9c3254dcbe99b3ea088a5d404b203ca9c72274deab8e09efb5dbd83f1 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[100,101,98,117,103],Self::V1 => &[101,114,114,111,114],Self::V2 => &[105,110,102,111],Self::V3 => &[119,97,114,110]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}if value==Self::V3.units(){return Some(Self::V3);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_59bbc60b3a0f5ee4bc8e187d22432888ad5beb217d9b47fe60919c5737e90f0c { V0 }
impl S_59bbc60b3a0f5ee4bc8e187d22432888ad5beb217d9b47fe60919c5737e90f0c { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,99,111,112,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_59f65ab3c960bc2442b0dbbc786406b913eab6e88cd30874d69f4ddffb43a053 { V0 }
impl S_59f65ab3c960bc2442b0dbbc786406b913eab6e88cd30874d69f4ddffb43a053 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[117,110,115,101,114,105,97,108,105,122,97,98,108,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_5acef923ee71bc5e25db9887343298cd16c035a802923db872c03dbf8a417caf { V0 }
impl S_5acef923ee71bc5e25db9887343298cd16c035a802923db872c03dbf8a417caf { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[110,111,110,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_5acf10eb2aee4e82590e1da96fd050c130df2b089dce94b31458a86b3b8bb62f { V0 }
impl S_5acf10eb2aee4e82590e1da96fd050c130df2b089dce94b31458a86b3b8bb62f { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,108,105,101,110,116,45,114,117,110,116,105,109,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_5b0bd6087382bb5815b1831b9e2541e247f6f79d26fd7c3f2710730fd64322d6 { V0 }
impl S_5b0bd6087382bb5815b1831b9e2541e247f6f79d26fd7c3f2710730fd64322d6 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,116,114,101,97,109,45,117,112,108,105,110,107,45,105,116,101,109]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_5b9d259acc6973c29166116296cc5fe70db8820884091ee10b45e6e9d83c2c15 { V0 }
impl S_5b9d259acc6973c29166116296cc5fe70db8820884091ee10b45e6e9d83c2c15 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[97,108,108,111,119]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_5c0f4cfc9c66a37211c759c65d6095a9a572622ef64d8c30a08014f95b929989 { V0 }
impl S_5c0f4cfc9c66a37211c759c65d6095a9a572622ef64d8c30a08014f95b929989 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[103,101,116,45,99,111,110,116,101,110,116,45,99,104,117,110,107]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_5c280682393d05a86bc89cdf9daec118e424eeadfb6a4b2668335c979d0e84c3 { V0, V1, V2 }
impl S_5c280682393d05a86bc89cdf9daec118e424eeadfb6a4b2668335c979d0e84c3 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[105,102,114,97,109,101],Self::V1 => &[107,101,121,98,111,97,114,100],Self::V2 => &[119,101,98,118,105,101,119]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_5c2ea296fc6527b692e16fcff4ae75955ef462228ef891d6a27ad063b197728c { V0, V1 }
impl S_5c2ea296fc6527b692e16fcff4ae75955ef462228ef891d6a27ad063b197728c { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[103,105,116],Self::V1 => &[114,101,103,105,115,116,114,121]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_5c8bbba31171835a80157c53737fc2fb926409435b04b18f6d260f3dbe47dbb7 { V0, V1, V2, V3 }
impl S_5c8bbba31171835a80157c53737fc2fb926409435b04b18f6d260f3dbe47dbb7 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[110,111,116,45,105,110,115,116,97,108,108,101,100],Self::V1 => &[115,105,103,110,101,100,45,111,117,116],Self::V2 => &[117,110,99,104,101,99,107,101,100],Self::V3 => &[117,110,118,101,114,105,102,105,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}if value==Self::V3.units(){return Some(Self::V3);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_5cf1e8d0a3c84960089fc3d3cd6fe30e30c84b9d5168c1f2903f41eb0c704af5 { V0 }
impl S_5cf1e8d0a3c84960089fc3d3cd6fe30e30c84b9d5168c1f2903f41eb0c704af5 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,108,105,101,110,116,45,115,111,117,114,99,101,45,114,101,115,112,111,110,115,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_5e30e9bbf06906379071e6c781b378710b5b8bfa2bc42bb4758da2a93cbd107f { V0 }
impl S_5e30e9bbf06906379071e6c781b378710b5b8bfa2bc42bb4758da2a93cbd107f { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,108,105,101,110,116,45,99,111,110,115,111,108,101,47,100,105,115,97,98,108,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_5e3cfaed57bafb4fee17910442ac3c68a8953ddd1fffcf557d522f1917b9f53c { V0 }
impl S_5e3cfaed57bafb4fee17910442ac3c68a8953ddd1fffcf557d522f1917b9f53c { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,108,105,101,110,116,45,114,101,113,117,101,115,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_5e6d51ab4dead333d01de74a8cdeb6aa697900ed5081ff3e347062fd18cc96af { V0 }
impl S_5e6d51ab4dead333d01de74a8cdeb6aa697900ed5081ff3e347062fd18cc96af { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,104,101,108,108,45,115,116,97,114,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_5f68a7aca06b4bb6fb8a90ef642c46b393665306ee9cc6268563202fca27b68a { V0 }
impl S_5f68a7aca06b4bb6fb8a90ef642c46b393665306ee9cc6268563202fca27b68a { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[101,118,97,108,117,97,116,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_611225c8c24462efe78a3b1c09526c9a865220621cdc53490e5afb0f130668f1 { V0 }
impl S_611225c8c24462efe78a3b1c09526c9a865220621cdc53490e5afb0f130668f1 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,104,97,114,101,45,114,112,99]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_611b27c3e6b3c960212af9f0f676aae65146512ccb9ceab636a95b7eec892659 { V0 }
impl S_611b27c3e6b3c960212af9f0f676aae65146512ccb9ceab636a95b7eec892659 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,110,97,112,115,104,111,116,45,99,104,97,110,103,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_6550aabe3786593ffbb1766f49ec5d85da7d021fcff54363b445507b24e5f38c { V0, V1, V2 }
impl S_6550aabe3786593ffbb1766f49ec5d85da7d021fcff54363b445507b24e5f38c { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,97,110,99,101,108,108,101,100],Self::V1 => &[102,97,105,108,101,100],Self::V2 => &[115,117,99,99,101,101,100,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_660b96a3639b8562f6c34e81b90d7ac6b6fde3df6cc3374d63e9bf03b110b00c { V0 }
impl S_660b96a3639b8562f6c34e81b90d7ac6b6fde3df6cc3374d63e9bf03b110b00c { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[117,110,100,101,102,105,110,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_66211fa825310d0fe5c37d38ba276f5e4113309182273673df01cb2528faef9d { V0, V1, V2 }
impl S_66211fa825310d0fe5c37d38ba276f5e4113309182273673df01cb2528faef9d { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[105,103,110,111,114,101],Self::V1 => &[105,110,104,101,114,105,116],Self::V2 => &[112,105,112,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2 { V0 }
impl S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[102,105,108,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_6735f9ab2b1f5000e8b164db3e83c251ad881f843742f5d02003419f448dc5d1 { V0 }
impl S_6735f9ab2b1f5000e8b164db3e83c251ad881f843742f5d02003419f448dc5d1 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[97,99,99,101,112,116,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_691faddd7b5f765ed84361b98922be8d50948ca2cfe6a95ad9e1fb405d32a34c { V0 }
impl S_691faddd7b5f765ed84361b98922be8d50948ca2cfe6a95ad9e1fb405d32a34c { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[114,101,97,100,121]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_6a193246962eebc875671451bef00437d6d84dd53afb7b9db6ff13d8dfe536df { V0 }
impl S_6a193246962eebc875671451bef00437d6d84dd53afb7b9db6ff13d8dfe536df { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[100,101,108,101,116,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_6a316dafbde30a6cf7fd0290f5adf135b0a1e7be084ed906067e160e91509eb6 { V0, V1, V2, V3, V4, V5, V6, V7, V8, V9, V10, V11, V12, V13, V14 }
impl S_6a316dafbde30a6cf7fd0290f5adf135b0a1e7be084ed906067e160e91509eb6 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[97,108,114,101,97,100,121,45,105,110,115,116,97,108,108,101,100],Self::V1 => &[97,109,98,105,103,117,111,117,115,45,105,110,115,116,97,108,108],Self::V2 => &[98,117,110,100,108,101,45,105,110,45,117,115,101],Self::V3 => &[105,110,99,111,109,112,97,116,105,98,108,101,45,118,101,114,115,105,111,110],Self::V4 => &[105,110,118,97,108,105,100,45,115,112,101,99],Self::V5 => &[109,97,110,97,103,101,109,101,110,116,45,114,101,113,117,105,114,101,100],Self::V6 => &[110,111,116,45,98,117,110,100,108,101],Self::V7 => &[110,111,116,45,114,101,109,111,118,97,98,108,101],Self::V8 => &[111,112,101,114,97,116,105,111,110,45,101,114,114,111,114],Self::V9 => &[115,116,97,108,101,45,97,112,112,114,111,118,97,108],Self::V10 => &[115,116,111,112,45,112,114,111,102,105,108,101],Self::V11 => &[117,110,97,100,100,114,101,115,115,97,98,108,101],Self::V12 => &[117,110,101,120,112,101,99,116,101,100,45,112,97,99,107,97,103,101],Self::V13 => &[117,110,107,110,111,119,110,45,112,108,117,103,105,110],Self::V14 => &[117,110,115,117,112,112,111,114,116,101,100,45,112,108,97,116,102,111,114,109]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}if value==Self::V3.units(){return Some(Self::V3);}if value==Self::V4.units(){return Some(Self::V4);}if value==Self::V5.units(){return Some(Self::V5);}if value==Self::V6.units(){return Some(Self::V6);}if value==Self::V7.units(){return Some(Self::V7);}if value==Self::V8.units(){return Some(Self::V8);}if value==Self::V9.units(){return Some(Self::V9);}if value==Self::V10.units(){return Some(Self::V10);}if value==Self::V11.units(){return Some(Self::V11);}if value==Self::V12.units(){return Some(Self::V12);}if value==Self::V13.units(){return Some(Self::V13);}if value==Self::V14.units(){return Some(Self::V14);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_6e7c59316ca95fd437109fb613cd99adf63b94ea43e73c828725c1509a15f468 { V0 }
impl S_6e7c59316ca95fd437109fb613cd99adf63b94ea43e73c828725c1509a15f468 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[104,97,110,100,108,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_6eb0524a2f5bf287eb5a60e88cad79f476ac7ca613fc97f58fd9ae77327fc875 { V0 }
impl S_6eb0524a2f5bf287eb5a60e88cad79f476ac7ca613fc97f58fd9ae77327fc875 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[102,115,45,99,97,108,108]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_7127e2f36172bd9c08e3d0307dcb82f6c390a9c449c8a33c9961e55ad890817a { V0 }
impl S_7127e2f36172bd9c08e3d0307dcb82f6c390a9c449c8a33c9961e55ad890817a { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,108,105,101,110,116,45,114,117,110,116,105,109,101,47,114,101,115,112,111,110,115,101,45,97,99,107,110,111,119,108,101,100,103,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_742dd0876c86e519802260ac9420ca28b2a39a7570738e57cec286a21fdd6427 { V0 }
impl S_742dd0876c86e519802260ac9420ca28b2a39a7570738e57cec286a21fdd6427 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,108,105,101,110,116,45,99,111,110,115,111,108,101,45,101,118,101,110,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_75557f7514abac4b3ce0ac00848cbe7c0b416e011759c78531c57e2d09d9dd72 { V0 }
impl S_75557f7514abac4b3ce0ac00848cbe7c0b416e011759c78531c57e2d09d9dd72 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[114,101,108,101,97,115,101,45,111,98,106,101,99,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_76d4a23e369c37b9ded0bc76896b360ce2abbc87e24c4fe01766f3751b597774 { V0 }
impl S_76d4a23e369c37b9ded0bc76896b360ce2abbc87e24c4fe01766f3751b597774 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[110,111,100,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_76f76ed1ae3f9f0776da3554461fcf7aa9f10029bff519e5f8db681783a9e8e5 { V0 }
impl S_76f76ed1ae3f9f0776da3554461fcf7aa9f10029bff519e5f8db681783a9e8e5 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[117,116,102,56]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_775f330599600946ddecf9a0bada6b8c6a4fdce75400373e8fb250f20abb1147 { V0 }
impl S_775f330599600946ddecf9a0bada6b8c6a4fdce75400373e8fb250f20abb1147 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,111,117,114,99,101,47,114,101,115,110,97,112,115,104,111,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_7869283c0d14273f720716309207a8f0c24606d03c679d6b68e656ed8d86241d { V0 }
impl S_7869283c0d14273f720716309207a8f0c24606d03c679d6b68e656ed8d86241d { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,116,97,116,105,99]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_78b26b7caa845a31443acc2f10a0bc9873b9e5208a2eac8543a5283dbc49c3e6 { V0 }
impl S_78b26b7caa845a31443acc2f10a0bc9873b9e5208a2eac8543a5283dbc49c3e6 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,108,105,101,110,116,45,114,117,110,116,105,109,101,47,114,101,113,117,101,115,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_7968a63ae22a34e1b7accaba86736bce1bbf20e6fd8c66706aa39ec630695f61 { V0 }
impl S_7968a63ae22a34e1b7accaba86736bce1bbf20e6fd8c66706aa39ec630695f61 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[105,110,104,101,114,105,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_7d6913c66ff478bf7c934c26bddd17b72415f32bedb598c634631839c30314ac { V0 }
impl S_7d6913c66ff478bf7c934c26bddd17b72415f32bedb598c634631839c30314ac { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[114,101,102,117,115,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_7d96278423bf22380d01a0755fcda7af2c389caf2e64153345467b962a05b780 { V0 }
impl S_7d96278423bf22380d01a0755fcda7af2c389caf2e64153345467b962a05b780 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[97,112,105,45,107,101,121]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_7f9c352fcf30fb536f10b56edf3e276c33b828a000d9fcd4bc9ec58d6fa11586 { V0 }
impl S_7f9c352fcf30fb536f10b56edf3e276c33b828a000d9fcd4bc9ec58d6fa11586 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[118,97,108,117,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_7ff0702c471b8b971d2c331e41e8e46deaab325c7887e34a9c30f7ceba55987f { V0, V1 }
impl S_7ff0702c471b8b971d2c331e41e8e46deaab325c7887e34a9c30f7ceba55987f { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[102,97,105,108,101,100],Self::V1 => &[117,110,107,110,111,119,110]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_80aac7f54504a63d051aed122e7e7b1ac2c4c864990f072ccac04952b9ffef27 { V0 }
impl S_80aac7f54504a63d051aed122e7e7b1ac2c4c864990f072ccac04952b9ffef27 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,116,97,108,101,45,118,105,101,119,112,111,114,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_83de6c23768a3f3d45062c2222faf1b857db3f7d181fe29323cb7f73300ca16a { V0 }
impl S_83de6c23768a3f3d45062c2222faf1b857db3f7d181fe29323cb7f73300ca16a { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,97,110,99,101,108]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_8430038703ae92c8ccc4ad9c95096015026fc05f4a6908488275ca2d109056bc { V0, V1, V2 }
impl S_8430038703ae92c8ccc4ad9c95096015026fc05f4a6908488275ca2d109056bc { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[105,110,118,97,108,105,100,45,102,114,97,109,101],Self::V1 => &[117,110,97,117,116,104,111,114,105,122,101,100],Self::V2 => &[118,101,114,115,105,111,110,45,109,105,115,109,97,116,99,104]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_8755b0e843aa1374c02ead0481664a3022c5fea15950444ee0aa5c2b27737cce { V0 }
impl S_8755b0e843aa1374c02ead0481664a3022c5fea15950444ee0aa5c2b27737cce { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[105,103,110,111,114,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_87b5bf3d07683591a2a59339e526d7a2b47251983962809755a57e42511b20c7 { V0 }
impl S_87b5bf3d07683591a2a59339e526d7a2b47251983962809755a57e42511b20c7 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[102,115,45,114,101,112,108,121]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_87cd3b094b03e54b1c12f24436de69e4bca2ecd57a7fb7efab2d314da3225082 { V0 }
impl S_87cd3b094b03e54b1c12f24436de69e4bca2ecd57a7fb7efab2d314da3225082 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,104,101,108,108,45,101,120,105,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_890e72f7822f93dca99f0176cadc0976ca48bb1c0f7fe539e05941f8eacfb7bb { V0 }
impl S_890e72f7822f93dca99f0176cadc0976ca48bb1c0f7fe539e05941f8eacfb7bb { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[105,110,118,97,108,105,100,45,99,97,112,97,98,105,108,105,116,105,101,115]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_89504f646710aa27cb000d1d7f5ec883b14fe84cc14262f5928a613a31f238a2 { V0 }
impl S_89504f646710aa27cb000d1d7f5ec883b14fe84cc14262f5928a613a31f238a2 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[116,111,111,108,45,99,97,108,108]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_8ace718207dd793346ef234f111009a7c60689ac5c9d016af36586b581ca42fd { V0 }
impl S_8ace718207dd793346ef234f111009a7c60689ac5c9d016af36586b581ca42fd { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,111,109,112,108,101,116,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_8e5e3ec026e65e386f7c13cdca57bf8f7802cc5371a60167e7dd4f726ebe99c8 { V0 }
impl S_8e5e3ec026e65e386f7c13cdca57bf8f7802cc5371a60167e7dd4f726ebe99c8 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[101,120,99,101,112,116,105,111,110]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5 { V0 }
impl S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[105,109,97,103,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_8edd9f9a2f1953f1f0c9a70cdc501b339f79401f0e94f893f41e0146ae997428 { V0 }
impl S_8edd9f9a2f1953f1f0c9a70cdc501b339f79401f0e94f893f41e0146ae997428 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[103,105,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_8f964bf1d3200a2973262ed274457d7cc379c9314a2dd51f22fc435898fe2d7e { V0 }
impl S_8f964bf1d3200a2973262ed274457d7cc379c9314a2dd51f22fc435898fe2d7e { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[111,98,106,101,99,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_913455d583352833649acd90eb53006e464f695d69dc1ff776022b1b9550d619 { V0, V1, V2, V3 }
impl S_913455d583352833649acd90eb53006e464f695d69dc1ff776022b1b9550d619 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[102,97,105,108,101,100],Self::V1 => &[115,116,97,108,101],Self::V2 => &[117,110,97,117,116,104,101,110,116,105,99,97,116,101,100],Self::V3 => &[117,110,107,110,111,119,110]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}if value==Self::V3.units(){return Some(Self::V3);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_91965d4c5f7bdb761a9865c0ede104576d129c661a00774850eb5ee1ec11922f { V0 }
impl S_91965d4c5f7bdb761a9865c0ede104576d129c661a00774850eb5ee1ec11922f { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,117,112,112,111,114,116,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_919e95258963e45bdd768399c0f935a4b83084d42ffe6fc009770e028991397f { V0 }
impl S_919e95258963e45bdd768399c0f935a4b83084d42ffe6fc009770e028991397f { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[111,112,101,110,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_9350c3e45983639c750cce76e69716abcedd5fcd7584a6b8ff2fa778850afa8f { V0, V1, V2 }
impl S_9350c3e45983639c750cce76e69716abcedd5fcd7584a6b8ff2fa778850afa8f { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[105,110,115,116,97,108,108,97,116,105,111,110],Self::V1 => &[109,105,115,115,105,110,103],Self::V2 => &[112,114,111,102,105,108,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_93b6eab89d32edb913eefdc6c22d304c31d4631938e45d4ab4ccf0a5e547061c { V0 }
impl S_93b6eab89d32edb913eefdc6c22d304c31d4631938e45d4ab4ccf0a5e547061c { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,111,117,114,99,101,47,99,108,111,115,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_956cf800b881b7a8aac39ddda96b0c454aa4bae77e1053ec99c1837debd9e693 { V0 }
impl S_956cf800b881b7a8aac39ddda96b0c454aa4bae77e1053ec99c1837debd9e693 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[101,114,114,111,114]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_962b47e5574b82806ec011d6ce5774e0d2e7f2ff7fc0d0beef6cef1ad5ced974 { V0, V1 }
impl S_962b47e5574b82806ec011d6ce5774e0d2e7f2ff7fc0d0beef6cef1ad5ced974 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[97,112,112,108,105,99,97,116,105,111,110],Self::V1 => &[98,111,111,116,115,116,114,97,112]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_9982c77107fc84c3a01ffcc418fc63bcfc463fc1806f5642ef9ef912679d5773 { V0 }
impl S_9982c77107fc84c3a01ffcc418fc63bcfc463fc1806f5642ef9ef912679d5773 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[100,105,115,97,98,108,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_9a16460a76b2e2464593c6ea7b6796274d83be5affb16fd60500eeab9c12ffaa { V0 }
impl S_9a16460a76b2e2464593c6ea7b6796274d83be5affb16fd60500eeab9c12ffaa { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,111,117,114,99,101,45,100,105,115,99,111,110,110,101,99,116,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_9e90ac9199a191a660777a223dcf8a88c13b00c4552899d7dc1d47d724b62a9f { V0 }
impl S_9e90ac9199a191a660777a223dcf8a88c13b00c4552899d7dc1d47d724b62a9f { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[97,115,115,101,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_a0b158da370aecc7149c3a636238a43261433399ef3115001086c09ce92bf7f3 { V0 }
impl S_a0b158da370aecc7149c3a636238a43261433399ef3115001086c09ce92bf7f3 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[110,111,45,112,114,111,100,117,99,101,114]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_a126bb29d4747e3aa989488adf1f8278ab38bc3bdf222a4d516a543b953e9800 { V0 }
impl S_a126bb29d4747e3aa989488adf1f8278ab38bc3bdf222a4d516a543b953e9800 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[97,119,97,105,116,45,112,114,111,109,105,115,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_a355ecc69440cd9cb0f7efa19ef298bce3206e9ab8c98660b8b831eec1f9bb9d { V0, V1 }
impl S_a355ecc69440cd9cb0f7efa19ef298bce3206e9ab8c98660b8b831eec1f9bb9d { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[97,117,116,111],Self::V1 => &[100,97,110,103,101,114,45,102,117,108,108,45,97,99,99,101,115,115]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_a4226181b332f1e7cbc54d4dda0cf4e3b97144f956dae03d821293807132132d { V0 }
impl S_a4226181b332f1e7cbc54d4dda0cf4e3b97144f956dae03d821293807132132d { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[109,111,100,101,108]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_a4e45d39032fc9551f62524186896e0dfeedd8c050807c79f9b1c0e265e403e6 { V0 }
impl S_a4e45d39032fc9551f62524186896e0dfeedd8c050807c79f9b1c0e265e403e6 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[102,97,105,108,117,114,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_a69f50eee46e418afc253e05b3768b9e53f8c2beb44287e16aea3f2de18b700f { V0 }
impl S_a69f50eee46e418afc253e05b3768b9e53f8c2beb44287e16aea3f2de18b700f { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[117,110,107,110,111,119,110]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_a8cbf8056767d3da01baff3822e998de0401f1ccd81bec3cd339c0ecacd39131 { V0 }
impl S_a8cbf8056767d3da01baff3822e998de0401f1ccd81bec3cd339c0ecacd39131 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,108,105,101,110,116,45,99,111,110,115,111,108,101,47,101,118,101,110,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_a91f201a93f492d9ffa739e9e7c02a6e6d28e0cd6afacfdb1274b82f01b822ee { V0 }
impl S_a91f201a93f492d9ffa739e9e7c02a6e6d28e0cd6afacfdb1274b82f01b822ee { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[105,110,115,116,97,108,108,97,98,108,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_ac9fdb54b49398e40c5486382a85c4e55ea656e234555249e2f968b4d877d904 { V0 }
impl S_ac9fdb54b49398e40c5486382a85c4e55ea656e234555249e2f968b4d877d904 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[98,97,115,101,108,105,110,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_ad1f6a1cad0a40ef361cad9758025e1674055f2798d345d99f8004e314ecaa14 { V0 }
impl S_ad1f6a1cad0a40ef361cad9758025e1674055f2798d345d99f8004e314ecaa14 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[102,117,108,102,105,108,108,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_adea598f730dfa782b9e38dccf785915c80b720ac0357519a1b02efeb466b663 { V0 }
impl S_adea598f730dfa782b9e38dccf785915c80b720ac0357519a1b02efeb466b663 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,110,97,112,115,104,111,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_aeeb10b177c5adb49ca5b1b710246a53295ed388fbd62db07d9455e1884f5e63 { V0 }
impl S_aeeb10b177c5adb49ca5b1b710246a53295ed388fbd62db07d9455e1884f5e63 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,111,117,114,99,101,47,114,101,112,108,97,99,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_b081115ed16a01cb30b7d14793a64013c764c6e092f5335fa90d29a01c7585fd { V0 }
impl S_b081115ed16a01cb30b7d14793a64013c764c6e092f5335fa90d29a01c7585fd { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[109,111,100,117,108,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_b223f5263a81d3c1b4b41e5736429a4dc9b7f8da550befd6c109e6614359233b { V0 }
impl S_b223f5263a81d3c1b4b41e5736429a4dc9b7f8da550befd6c109e6614359233b { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[109,101,110,117]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_b2c41c1da87ddee3b4f48ca6b2902f861d40e5635054c61a9e2d1b7a709625aa { V0 }
impl S_b2c41c1da87ddee3b4f48ca6b2902f861d40e5635054c61a9e2d1b7a709625aa { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[119,97,105,116,105,110,103,45,97,117,116,104,111,114,105,122,97,116,105,111,110]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_b309a0134773b80571c2f1bc7e563fdcbd3786fa27e00f66ee7aff1ccd6a8a9e { V0 }
impl S_b309a0134773b80571c2f1bc7e563fdcbd3786fa27e00f66ee7aff1ccd6a8a9e { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[49,50,55,46,48,46,48,46,49]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_b4b80f98fbe1265ca12a8cfda4febff6e94d9098a80a90f498bc578165d81f78 { V0 }
impl S_b4b80f98fbe1265ca12a8cfda4febff6e94d9098a80a90f498bc578165d81f78 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,108,105,101,110,116,45,115,111,117,114,99,101,115,47,114,101,113,117,101,115,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_b576622fe8bfb3890fb538fe1eb9ac6050c3f6ed2407d239873f80d6acbe073d { V0 }
impl S_b576622fe8bfb3890fb538fe1eb9ac6050c3f6ed2407d239873f80d6acbe073d { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,108,111,115,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_ba0f87936a8e76ad23fa9ccb17dda9c1986e4ceaaec226c122a27a46b78bd314 { V0 }
impl S_ba0f87936a8e76ad23fa9ccb17dda9c1986e4ceaaec226c122a27a46b78bd314 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,111,117,114,99,101,47,111,112,101,110]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_ba86900e0d27c44a415058cd1d94a93a4bf6909b14e1e868905a51513b53811d { V0, V1 }
impl S_ba86900e0d27c44a415058cd1d94a93a4bf6909b14e1e868905a51513b53811d { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[82,117,110,116,105,109,101,46,99,111,110,115,111,108,101,65,80,73,67,97,108,108,101,100],Self::V1 => &[82,117,110,116,105,109,101,46,101,120,99,101,112,116,105,111,110,84,104,114,111,119,110]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_bd0adb0f7686a86819b576a195d24d44274f676b36ca9a12af03bc899c5b26ec { V0, V1 }
impl S_bd0adb0f7686a86819b576a195d24d44274f676b36ca9a12af03bc899c5b26ec { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[103,104,111,115,116],Self::V1 => &[112,114,105,109,97,114,121]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_be210e74f67120027267abc475df0dfdec16aa5522078b9057df740f09ff395a { V0 }
impl S_be210e74f67120027267abc475df0dfdec16aa5522078b9057df740f09ff395a { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[114,101,108,101,97,115,101,45,111,98,106,101,99,116,45,103,114,111,117,112]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_be772b96bdf1a59e00d824160e3b2e91e0369e85be3e909ae0ce4ce83e3d07df { V0, V1, V2 }
impl S_be772b96bdf1a59e00d824160e3b2e91e0369e85be3e909ae0ce4ce83e3d07df { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,99,114,105,112,116],Self::V1 => &[115,99,114,105,112,116,97,110,100,115,116,121,108,101],Self::V2 => &[115,116,121,108,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_bf1750753e72bbadfd15a60f1c8f4fdef126872028fa20a8ac019b603fc63851 { V0 }
impl S_bf1750753e72bbadfd15a60f1c8f4fdef126872028fa20a8ac019b603fc63851 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[114,101,115,116,97,114,116,45,114,101,113,117,105,114,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_bf7a88ca3a8033eb04bee1a6a50ec16d1918022dea868871b4c1f6ff09da837b { V0 }
impl S_bf7a88ca3a8033eb04bee1a6a50ec16d1918022dea868871b4c1f6ff09da837b { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[103,101,116,45,112,114,111,112,101,114,116,105,101,115]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_c12b1f9c33ad9b9accab52fa75f855cad39cd5251971d4bf7b776cd19bb1b200 { V0 }
impl S_c12b1f9c33ad9b9accab52fa75f855cad39cd5251971d4bf7b776cd19bb1b200 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[97,118,97,105,108,97,98,108,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_c245567cf1543faf6e731158a5b037020df179415e1ee41b736ec03b4c44eed1 { V0 }
impl S_c245567cf1543faf6e731158a5b037020df179415e1ee41b736ec03b4c44eed1 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[112,114,111,118,105,100,101,114]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_c330456e5d61a21f2005f5d7321a9c895317606d3ce08a39297c02853148fca1 { V0 }
impl S_c330456e5d61a21f2005f5d7321a9c895317606d3ce08a39297c02853148fca1 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[116,111,111,108,45,97,100,100,105,116,105,111,110]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_c4a65b1f215de805057e9b3bb65e8dc75731b346183deea7b1f3435a2f93574a { V0 }
impl S_c4a65b1f215de805057e9b3bb65e8dc75731b346183deea7b1f3435a2f93574a { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[108,105,115,116,45,115,99,114,105,112,116,115]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_c612f65af5874764be593c83fc2bb1186d8ef8a136968c740c1cb611d43898d9 { V0 }
impl S_c612f65af5874764be593c83fc2bb1186d8ef8a136968c740c1cb611d43898d9 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[111,112,101,110]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_c9680df45a04a31d289589dee59ba91ccf7927d589105ff7a089fdd9a8f9e341 { V0 }
impl S_c9680df45a04a31d289589dee59ba91ccf7927d589105ff7a089fdd9a8f9e341 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[101,120,97,99,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_ca2f4dc3c287310fa0ec2be06cd9986efad6bb39b1c81733ca531418f0c3c4d8 { V0, V1 }
impl S_ca2f4dc3c287310fa0ec2be06cd9986efad6bb39b1c81733ca531418f0c3c4d8 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[113,117,101,117,101],Self::V1 => &[115,116,101,101,114]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_ca5f0a3d6ed927a4abe0e5bb225fb763bd85b44755c8cc3fd239801e3fdf5559 { V0 }
impl S_ca5f0a3d6ed927a4abe0e5bb225fb763bd85b44755c8cc3fd239801e3fdf5559 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[110,101,120,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_cb8a280d1dd79da8a4a3493aff9f43441b4358f75776d7c5e963b79f648a6861 { V0, V1, V2 }
impl S_cb8a280d1dd79da8a4a3493aff9f43441b4358f75776d7c5e963b79f648a6861 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[66,111,120],Self::V1 => &[66,117,116,116,111,110],Self::V2 => &[84,101,120,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_cbadf5f0e598a144ec96a711db741c6f756228e41c19ea080e44e5e730e80163 { V0 }
impl S_cbadf5f0e598a144ec96a711db741c6f756228e41c19ea080e44e5e730e80163 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[97,100,97,112,116,101,114,45,108,117,105,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_cbc677b23f5d6a2f1b9299cb25e24024eb853281f72a94d2249e621f86498dbc { V0 }
impl S_cbc677b23f5d6a2f1b9299cb25e24024eb853281f72a94d2249e621f86498dbc { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,108,101,97,110,117,112]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_cc01241fb837267e097498c5bad2efbd31cc7547473566c55e2495ea52d53585 { V0, V1, V2, V3, V4 }
impl S_cc01241fb837267e097498c5bad2efbd31cc7547473566c55e2495ea52d53585 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[97,98,115,101,110,116],Self::V1 => &[101,114,114,111,114],Self::V2 => &[112,97,114,116,105,97,108],Self::V3 => &[115,99,104,101,109,97],Self::V4 => &[117,110,115,117,112,112,111,114,116,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}if value==Self::V3.units(){return Some(Self::V3);}if value==Self::V4.units(){return Some(Self::V4);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_cce7806ebea2aaa2f59633463f53d6582c817a3d0a516cd385857167273fafd8 { V0, V1 }
impl S_cce7806ebea2aaa2f59633463f53d6582c817a3d0a516cd385857167273fafd8 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,105,103,110,101,100,45,111,117,116],Self::V1 => &[117,110,118,101,114,105,102,105,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_cd94b2db8a459d9376730428c827a9844d025bd5fe9716ae2da44c1a82d88420 { V0 }
impl S_cd94b2db8a459d9376730428c827a9844d025bd5fe9716ae2da44c1a82d88420 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[103,108,111,98,97,108,45,108,101,120,105,99,97,108,45,115,99,111,112,101,45,110,97,109,101,115]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_ce5ddeb111be91a32c8d2a395d7a1d6a167434e10c86a8f0660f02e7da24a467 { V0 }
impl S_ce5ddeb111be91a32c8d2a395d7a1d6a167434e10c86a8f0660f02e7da24a467 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[109,105,115,115,105,110,103]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_cec35d191f4a2ca2e8d72e0d763c69a3ab0876b05292f7accca6d7511ab9baf0 { V0 }
impl S_cec35d191f4a2ca2e8d72e0d763c69a3ab0876b05292f7accca6d7511ab9baf0 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[117,115,101,114]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_d088e8445eb19180db274428cc0f99ffb7335ee88461bcd11597821246346a9a { V0, V1, V2 }
impl S_d088e8445eb19180db274428cc0f99ffb7335ee88461bcd11597821246346a9a { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[110,111,116,45,105,110,115,116,97,108,108,101,100],Self::V1 => &[117,110,99,104,101,99,107,101,100],Self::V2 => &[117,110,99,111,110,102,105,103,117,114,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_d26a77d6c7339446821f67bcae2ca730f40740114058cf51ed3e1012f514fab2 { V0, V1, V2, V3 }
impl S_d26a77d6c7339446821f67bcae2ca730f40740114058cf51ed3e1012f514fab2 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[109,97,110,97,103,101,114,45,117,110,99,111,110,102,105,114,109,101,100],Self::V1 => &[110,111,45,108,105,115,116,101,110,101,114],Self::V2 => &[112,114,111,98,101,45,117,110,97,118,97,105,108,97,98,108,101],Self::V3 => &[115,97,109,101,45,108,105,115,116,101,110,101,114]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}if value==Self::V3.units(){return Some(Self::V3);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_d315a6b6e286a6662fb85ddbf3ca21aa9bd84435f2d4e2ff8019ec7038577b30 { V0 }
impl S_d315a6b6e286a6662fb85ddbf3ca21aa9bd84435f2d4e2ff8019ec7038577b30 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,108,105,101,110,116,45,114,117,110,116,105,109,101,45,114,101,115,112,111,110,115,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_d31ead649970149dfa3724ceba49c065843f888f8d815a3c60a663ddf832356b { V0 }
impl S_d31ead649970149dfa3724ceba49c065843f888f8d815a3c60a663ddf832356b { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[117,116,102,45,56]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_d475874e3266966d598f0769b52f4449f9614cff7886639ef175a088baf03f03 { V0 }
impl S_d475874e3266966d598f0769b52f4449f9614cff7886639ef175a088baf03f03 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[101,110,100,112,111,105,110,116,45,110,111,116,45,111,102,102,101,114,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_d497b2098500af85f282ed66d7faa24f83eb1bd2e849b83372defbe08d09b74d { V0, V1, V2, V3, V4, V5 }
impl S_d497b2098500af85f282ed66d7faa24f83eb1bd2e849b83372defbe08d09b74d { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[105,110,116,101,114,110,97,108,45,101,114,114,111,114],Self::V1 => &[105,110,118,97,108,105,100,45,114,101,113,117,101,115,116],Self::V2 => &[111,98,106,101,99,116,45,110,111,116,45,102,111,117,110,100],Self::V3 => &[114,101,115,117,108,116,45,116,111,111,45,108,97,114,103,101],Self::V4 => &[116,105,109,101,111,117,116],Self::V5 => &[117,110,115,117,112,112,111,114,116,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}if value==Self::V3.units(){return Some(Self::V3);}if value==Self::V4.units(){return Some(Self::V4);}if value==Self::V5.units(){return Some(Self::V5);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_d59e52287d1da7adf6d27e43b98593065f3ac08242aba049ec1f7180c4daedfa { V0, V1 }
impl S_d59e52287d1da7adf6d27e43b98593065f3ac08242aba049ec1f7180c4daedfa { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,108,105,101,110,116],Self::V1 => &[104,111,115,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_d5f3a598f88198e93dab0f2fa15b010573376ae2decf05b23b937d69bc023cc3 { V0 }
impl S_d5f3a598f88198e93dab0f2fa15b010573376ae2decf05b23b937d69bc023cc3 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,108,105,101,110,116,45,99,111,110,115,111,108,101,47,101,110,97,98,108,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_d608c76527c1109e766dad7ca7bf1a1ae8543a0bfb4a0bef1448f8d9c393ea35 { V0 }
impl S_d608c76527c1109e766dad7ca7bf1a1ae8543a0bfb4a0bef1448f8d9c393ea35 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,116,114,101,97,109,45,105,116,101,109]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251 { V0 }
impl S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,111,110,110,101,99,116,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_d6f289b8d28a5db2a1bb96b9f184bde4c8e72601edce6f10bbb384995b52ff72 { V0 }
impl S_d6f289b8d28a5db2a1bb96b9f184bde4c8e72601edce6f10bbb384995b52ff72 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[114,101,98,117,105,108,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_da87cec49bf9fa9cd3e1d89529394835c61463b339c918d476ce2aed9860e593 { V0, V1, V2 }
impl S_da87cec49bf9fa9cd3e1d89529394835c61463b339c918d476ce2aed9860e593 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[97,110,115,119,101,114,101,100],Self::V1 => &[102,97,105,108,101,100],Self::V2 => &[112,101,110,100,105,110,103]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_daab63b34064b8127359da0cad4fc68af781f433304d9e2e9c6d9b539882e17a { V0 }
impl S_daab63b34064b8127359da0cad4fc68af781f433304d9e2e9c6d9b539882e17a { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[105,110,118,97,108,105,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_daf07c749f08d32fa8da120a9bd98a93bcd9df2df8fd11b9e3caa916ec87a0e8 { V0 }
impl S_daf07c749f08d32fa8da120a9bd98a93bcd9df2df8fd11b9e3caa916ec87a0e8 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[108,111,97,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_daf95caddbc5cad78870f8bce374dc97f1d195ca7c064ec0f3a8e441f73a01b2 { V0 }
impl S_daf95caddbc5cad78870f8bce374dc97f1d195ca7c064ec0f3a8e441f73a01b2 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,116,114,101,97,109,45,99,97,110,99,101,108]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_db44f7fb88e027e9c2e4bcdaf66767d4b212c0dc8ec2a5631c2a1e0ba4641593 { V0 }
impl S_db44f7fb88e027e9c2e4bcdaf66767d4b212c0dc8ec2a5631c2a1e0ba4641593 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,116,97,114,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_dcf8d25e4236f77e4c15c0b03c51c61e25b327be06e400eaf5dd60664ca3f1aa { V0 }
impl S_dcf8d25e4236f77e4c15c0b03c51c61e25b327be06e400eaf5dd60664ca3f1aa { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[111,117,116,112,117,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_dd8c1b0ad3072c05649acf1a616f01d00a9d117a848f7476549c0602c0453498 { V0 }
impl S_dd8c1b0ad3072c05649acf1a616f01d00a9d117a848f7476549c0602c0453498 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[114,101,97,115,111,110,105,110,103]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_dd9b736eba005beb71603313599789be6795ccf411519d49c83e913f7a30951d { V0 }
impl S_dd9b736eba005beb71603313599789be6795ccf411519d49c83e913f7a30951d { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[110,117,109,101,114,105,99]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_df299fb9369b877a89a3271add35467eee681786abbf01db3056a9b9d2f25b3d { V0, V1 }
impl S_df299fb9369b877a89a3271add35467eee681786abbf01db3056a9b9d2f25b3d { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,116,100,101,114,114],Self::V1 => &[115,116,100,111,117,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_e19f125ad83f6f3e3112272a5d5e9b97fcbd7d0ba427e344044746dc9bb2d8ee { V0, V1 }
impl S_e19f125ad83f6f3e3112272a5d5e9b97fcbd7d0ba427e344044746dc9bb2d8ee { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[111,112,101,110],Self::V1 => &[115,101,108,101,99,116,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_e2a3cb1755990644f65ca31732966444a93078caedc02889dc229f169ef45a70 { V0, V1, V2 }
impl S_e2a3cb1755990644f65ca31732966444a93078caedc02889dc229f169ef45a70 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[97,108,108],Self::V1 => &[110,111,110,101],Self::V2 => &[115,101,108,101,99,116,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_e879c89d4cc528bb5d63a9b7a487c09ad4f5d8536e33f57659248d1ec5a789f4 { V0, V1, V2, V3, V4 }
impl S_e879c89d4cc528bb5d63a9b7a487c09ad4f5d8536e33f57659248d1ec5a789f4 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[97,117,116,104,111,114,105,122,105,110,103],Self::V1 => &[99,97,110,99,101,108,108,105,110,103],Self::V2 => &[99,104,101,99,107,105,110,103],Self::V3 => &[100,111,119,110,108,111,97,100,105,110,103],Self::V4 => &[115,105,103,110,105,110,103,45,111,117,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}if value==Self::V3.units(){return Some(Self::V3);}if value==Self::V4.units(){return Some(Self::V4);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_e9f85b9ef66350c6790b49ff20bcd88523925e19c09c465f26de0d1a1b915e66 { V0, V1, V2, V3 }
impl S_e9f85b9ef66350c6790b49ff20bcd88523925e19c09c465f26de0d1a1b915e66 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[97,117,116,104,111,114,105,122,105,110,103],Self::V1 => &[99,97,110,99,101,108,108,105,110,103],Self::V2 => &[99,104,101,99,107,105,110,103],Self::V3 => &[100,111,119,110,108,111,97,100,105,110,103]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}if value==Self::V3.units(){return Some(Self::V3);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_ea2e452fbd548992c5450062bb52426d44f35d2718741ce262e965a6cf0caac9 { V0 }
impl S_ea2e452fbd548992c5450062bb52426d44f35d2718741ce262e965a6cf0caac9 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[114,101,116,114,121]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_ead8a09a5892d366fef76ba09f606de741fa5834a95df053abcfc982c67e4843 { V0 }
impl S_ead8a09a5892d366fef76ba09f606de741fa5834a95df053abcfc982c67e4843 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[110,101,118,101,114]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_eb7aa3a98be56e31d18ef2402fc3db511971f8ca5bf8bab2b80ad81af8ca2b58 { V0 }
impl S_eb7aa3a98be56e31d18ef2402fc3db511971f8ca5bf8bab2b80ad81af8ca2b58 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[110,112,109]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_ecc8f5973dc3b320251caea520d45fabe1b2b8d26caab4c7056381b647a26ed1 { V0 }
impl S_ecc8f5973dc3b320251caea520d45fabe1b2b8d26caab4c7056381b647a26ed1 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[112,97,117,115,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_ed57be7411e445b330ac66d8c5d4e472a175fc9200ebc8d4a559e643aedce7d7 { V0 }
impl S_ed57be7411e445b330ac66d8c5d4e472a175fc9200ebc8d4a559e643aedce7d7 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,97,112,97,98,105,108,105,116,105,101,115]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_ed954e41fa3f395cec1efad3a62700fe6cef1c2e7f39e9ac3f32207ee2542fb2 { V0 }
impl S_ed954e41fa3f395cec1efad3a62700fe6cef1c2e7f39e9ac3f32207ee2542fb2 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[100,101,102,97,117,108,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_eea00f16c175a2d579a9c825e7ec2f320fc3819c971035c858ae7d331be41d0a { V0, V1 }
impl S_eea00f16c175a2d579a9c825e7ec2f320fc3819c971035c858ae7d331be41d0a { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[97,100,100,114,101,115,115,101,100],Self::V1 => &[97,108,108]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_efb9258c33f59f6b4cf107dad6ec033a980afc8d97889b081d0ab4c31a7d70e9 { V0, V1, V2, V3, V4, V5, V6 }
impl S_efb9258c33f59f6b4cf107dad6ec033a980afc8d97889b081d0ab4c31a7d70e9 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[97,117,116,104,111,114,105,122,105,110,103],Self::V1 => &[99,97,110,99,101,108,108,105,110,103],Self::V2 => &[99,104,101,99,107,105,110,103],Self::V3 => &[99,111,110,102,105,103,117,114,105,110,103],Self::V4 => &[100,111,119,110,108,111,97,100,105,110,103],Self::V5 => &[115,105,103,110,105,110,103,45,111,117,116],Self::V6 => &[118,101,114,105,102,121,105,110,103]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}if value==Self::V3.units(){return Some(Self::V3);}if value==Self::V4.units(){return Some(Self::V4);}if value==Self::V5.units(){return Some(Self::V5);}if value==Self::V6.units(){return Some(Self::V6);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_f01907aba60a697bfa0cec7897e516b1ef970316d34d92a3bf995927213fcb9e { V0 }
impl S_f01907aba60a697bfa0cec7897e516b1ef970316d34d92a3bf995927213fcb9e { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[117,110,105,113,117,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_f03bd6c6963058577c8d65edfdd3be3e5396fbfa162e9bd1bc82cc55181a5d6e { V0, V1 }
impl S_f03bd6c6963058577c8d65edfdd3be3e5396fbfa162e9bd1bc82cc55181a5d6e { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[108,105,115,116],Self::V1 => &[114,101,109,111,118,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_f107e1ca33f1ee267fa4918d14803932cf89a8cf6249e76535371270646718d6 { V0, V1, V2 }
impl S_f107e1ca33f1ee267fa4918d14803932cf89a8cf6249e76535371270646718d6 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[65,80,80,82,79,86,65,76,95,67,65,78,67,69,76,76,69,68],Self::V1 => &[65,80,80,82,79,86,65,76,95,82,69,74,69,67,84,69,68],Self::V2 => &[65,80,80,82,79,86,65,76,95,85,78,65,86,65,73,76,65,66,76,69]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_f1b993379b8846ed8156d0fcfac0a30afceefd067320d355c8e3b6fd44d556f9 { V0, V1, V2, V3, V4, V5 }
impl S_f1b993379b8846ed8156d0fcfac0a30afceefd067320d355c8e3b6fd44d556f9 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,111,109,112,97,99,116],Self::V1 => &[100,101,116,97,105,108,101,100],Self::V2 => &[101,120,112,97,110,100,101,100],Self::V3 => &[110,111,114,109,97,108],Self::V4 => &[115,116,97,110,100,97,114,100],Self::V5 => &[118,101,114,98,111,115,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}if value==Self::V2.units(){return Some(Self::V2);}if value==Self::V3.units(){return Some(Self::V3);}if value==Self::V4.units(){return Some(Self::V4);}if value==Self::V5.units(){return Some(Self::V5);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_f28b4083ffb62d2dab310774c3749a485f63ae03889b4241a9fd70e673d626f1 { V0 }
impl S_f28b4083ffb62d2dab310774c3749a485f63ae03889b4241a9fd70e673d626f1 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,111,114,100,105,115,45,116,114,101,101,47,103,101,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_f548713923151a701eb38f193f66aa64b12651ce06bf09555f9cbde2d0e8815e { V0 }
impl S_f548713923151a701eb38f193f66aa64b12651ce06bf09555f9cbde2d0e8815e { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,116,114,101,97,109,45,111,112,101,110]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_f6abf0bd02e60872820b6da842fbfbc3fa243a1373672a372b3de2f9016a18f4 { V0 }
impl S_f6abf0bd02e60872820b6da842fbfbc3fa243a1373672a372b3de2f9016a18f4 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[116,111,111,108,45,114,101,109,111,118,97,108]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_f7a955ac9466f2058257d8165a35b892307068d9ec8cf5bd73a2ca7100b5e027 { V0, V1 }
impl S_f7a955ac9466f2058257d8165a35b892307068d9ec8cf5bd73a2ca7100b5e027 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[105,110,115,116,97,108,108,97,116,105,111,110],Self::V1 => &[112,114,111,102,105,108,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}if value==Self::V1.units(){return Some(Self::V1);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_f84c7290744aa85598bbc4bd0708841937a6eae4fd1ccd8691d907f988f12bcd { V0 }
impl S_f84c7290744aa85598bbc4bd0708841937a6eae4fd1ccd8691d907f988f12bcd { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,108,105,101,110,116,45,114,117,110,116,105,109,101,47,114,101,115,112,111,110,115,101]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_fa424aa176746c93182ce5e4f75d367a2af1adfcf1edfab7f8bf38a538fa43ad { V0 }
impl S_fa424aa176746c93182ce5e4f75d367a2af1adfcf1edfab7f8bf38a538fa43ad { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[102,97,105,108,101,100]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_fbec22a6285098947f4f42de2001699515202ab76e454bcc1e99d0a68bf9e129 { V0 }
impl S_fbec22a6285098947f4f42de2001699515202ab76e454bcc1e99d0a68bf9e129 { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[115,116,114,101,97,109,45,110,101,120,116]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_fee157a31faf7952c85c12e0c046d262146911483d994fa9630d7133f70a6b0f { V0 }
impl S_fee157a31faf7952c85c12e0c046d262146911483d994fa9630d7133f70a6b0f { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[114,101,99,111,110,110,101,99,116,105,110,103]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)] pub enum S_ff131dd11a28e7603a4e17be475c3d8cdb9ced3d0b2421f6344393c3aaf471bc { V0 }
impl S_ff131dd11a28e7603a4e17be475c3d8cdb9ced3d0b2421f6344393c3aaf471bc { pub fn units(self)->&'static [u16]{match self{Self::V0 => &[99,111,110,110,101,99,116,105,110,103]}} pub fn from_units(value:&[u16])->Option<Self>{if value==Self::V0.units(){return Some(Self::V0);}None} }
pub enum B_129a98888c8621e7cd65a20d44af2e6056e5d2a271380b93ac17daedec2e76ed {}
pub enum B_12f34a486271f5ac3c09f7e3ae565f8dc4d01a8966670865aa96cbceba8d346d {}
pub enum B_2921450839e7db76a6f7619b574539bd32485b0a7523e12ce179f835b4718a0f {}
pub enum B_2d89adb921c2113c4b563bcdf7193920a653a29809a657d9c98a29f483df452c {}
pub enum B_2f0a150c5539b08764b24fb173c3e75fff61dfacb7be7f77fd5c488bf4d3f783 {}
pub enum B_32865b0def1a97d87ae0fe142e3a27ec370babd2a262897702575992387cddb5 {}
pub enum B_331c02e03929ebd208f9b3216d196427acb29fd7561a63cbcaa148997db2f086 {}
pub enum B_35da73cca0c054a34045c3e84fa5e292f1f741f151c9a444cc0921cf7674d548 {}
pub enum B_3f0dd35eb92cb1565b36a7b3c7f2ab781ff2056653fc15991f2001fe64477991 {}
pub enum B_412eff458a469621db2b1eec34bfd8d08119f11548862d228dad79c3a478a4dc {}
pub enum B_462ea6a31ee754785aa722feb9545c332efb04a3caccc0cb27796992674b6c69 {}
pub enum B_47f34e3b01903c141114b8fb5ccd376eb2156d83b30b0d837ae8be23b5751164 {}
pub enum B_5b2d1c68e0123d839a87795215263367f02c83c049b7d3c9697236d8064d5950 {}
pub enum B_772d883782fbfa9cba3a6cdd39d47ed1f7c9a52e1227fe73e6fcba6c48ee1b81 {}
pub enum B_856c4fa9dbbd528af390baf3ae353e5eeacea0c89224b8446be2b78ee90417a9 {}
pub enum B_894064a45cf63885c444adb1387b095ed0c6760bb98cf4ce0af6c90ca04fe334 {}
pub enum B_8b3104a7c7357af5612f51ccea04b583f246951c004ecf10b87aa88b63b4bf16 {}
pub enum B_8d407f25287cd0c9babe76ec730bcf4c1b30aba0ff9b1bb0198ace422118facc {}
pub enum B_965b760c9f2ffacd46a2ef23ab30022fd2c0133350f9061aaf927877cf6a8207 {}
pub enum B_a1232b6ed8de2b7b8cfc11ee7527240f7e39983da226e1439efc4161ca1b9be2 {}
pub enum B_adb3288497c4f4add9cd139b6b09fd8d512df23f601327b0f450aa3eab008317 {}
pub enum B_b7b02621556b9a76793750461a747d6086784f348e6f42c3c1796cf8acd5082e {}
pub enum B_bfef5a7f898c688a02537ce6606feea342eb69a4880ab358ea285a246e3e6036 {}
pub enum B_c6cc400cc53bbf4b97769a24c4ae86398085bf60c8fea18d17142c46599494d6 {}
pub enum B_ca0d71a51f4b7419ea8f2a049869287f381f1060040ea5fa6a2c2cc3c8362529 {}
pub enum B_e297ae43461ba896a158f9af142c3999f07d89c1886a00230bd6502fc8a9e3ba {}
pub enum B_e7cabb8dc91b285e107832a2cccc52300b2cf2ba2108b313e56d062cdd3a40c3 {}
pub enum B_e95d9ec7e111d0c35cdb889725c35890add97e3052ee119dabe588b9b914c59d {}
pub enum M_get {} impl<T> Reader<M_get,T> { pub fn m_get(&self)->Result<T,Thrown>{(self.observe)()} }
mod string_only {pub trait Sealed{}}
pub trait StringValue: string_only::Sealed + Clone {}
impl<T:string_only::Sealed+Clone> StringValue for T{}
impl string_only::Sealed for crate::wire::WireText{}
impl<B> string_only::Sealed for crate::brand::BrandedString<B>{}
impl string_only::Sealed for S_00290997253be5c614f54ca1d8e2a3ee06fd42d2ed026e2e2b77562d605a6c56{}
impl string_only::Sealed for S_0088886e451f496cab59126f8a951a71d6edc5fba5c5cbe2766c1103402a4571{}
impl string_only::Sealed for S_00a94bbb378c55cfc08dc90750684663b979f7e0b7bce8158e91cdead820a190{}
impl string_only::Sealed for S_01595815d6d6376c3ac71fce6d62ae9af0edbe588694f9eee07cf38d6f27fa30{}
impl string_only::Sealed for S_01d59b3863fc0edd62d83aba841bb95e17851fb1bedffd6cf40738cd618c46e3{}
impl string_only::Sealed for S_03414a06b8cf657f6b1b4a220690030decf899eebf8963c55a2f4531ea1e3294{}
impl string_only::Sealed for S_0434cecca099a1f697e432788ac5704fe8b8165557b3c57bc5ba7d81df517df1{}
impl string_only::Sealed for S_04ea3d989069b90038955749a5cb4a52d83887b7451d32c466fd358c96b0c5d5{}
impl string_only::Sealed for S_05ecbee5e5f632b1049242669cf9cbd711d71c65d1fdfaca8a89794919293432{}
impl string_only::Sealed for S_07a40ef197f50cc87e21c1578d427ba3b77ee48463ea33fb2f4e46579c662707{}
impl string_only::Sealed for S_07c8d8892461f433b712eedd21261ddd99d56b27b1ef8eb101a51aef5e8dc66c{}
impl string_only::Sealed for S_09249cdcf298d0a82544479d25b03416802842ba939e227ac3b17c3085b87855{}
impl string_only::Sealed for S_0c0369ae6ab2cd01b262d7628bcc1ab3370a33319c6c502a23b169ae06416e57{}
impl string_only::Sealed for S_0c2661614ad6a5d49ced80affab5b823669fbdde336cbf8423fb20cc6f038693{}
impl string_only::Sealed for S_0e69218921788e976304db5d8ee0dc40c36aa108e513d17b4f765ade0f221b80{}
impl string_only::Sealed for S_0e7bfe86a1a0c764824d2477b95dc0becf8a87bd0f8e4b6f1043c8eebe909d2b{}
impl string_only::Sealed for S_0f1189b9d4c740ee674b4610b58d9ad63bc610db5bf287c0932214165fa85a3a{}
impl string_only::Sealed for S_0ffb4529398778a8df845ac901e5f4c7611e9d745e478f1786b5018d2a9eaff2{}
impl string_only::Sealed for S_10ff8b1f314d7166223db6f747cd094659e0a30cea06091fd91af4c5def686d8{}
impl string_only::Sealed for S_11a284de0f4237f455acbaec748b07c1b8f7d217ba6497d5ab98b234fc0d9033{}
impl string_only::Sealed for S_127525194534f003e679fef7d33e828b3d4e1a57489a7d9b96b4560264e1d0a2{}
impl string_only::Sealed for S_141f13e8507367689214fe54726101c8924c80c11d9b74b86597c2d493037259{}
impl string_only::Sealed for S_14326ea7da476dc64b91a376e851d9f14e7e5c1bc61841f15043cb56aa326aa6{}
impl string_only::Sealed for S_14443a6ed91e90acb8b28f1c3ef08ca77d4db61ddd9a887ae1bfcde55c74cfa7{}
impl string_only::Sealed for S_144a604d9d11d9b92208992014bd4971fefc0a79609ba84b2da763095c68166a{}
impl string_only::Sealed for S_15cb565d9848a40222aeb7485c54fefea80a446a24432af460b5310e03907105{}
impl string_only::Sealed for S_15e94290d3a3a091e411926d53b40f6cb7849e735d64392da1db57e7922b8a4c{}
impl string_only::Sealed for S_1985b88c83d9bfb64df06a3e055d6a028573902da180fc2033d11c8508ea42f7{}
impl string_only::Sealed for S_199d99aec85eb428931d1fea815ab3c103b778f0c1ebd7f5dd76a11dc79307cf{}
impl string_only::Sealed for S_1a51210139a23a515a4ad6ba0266e861efa027a195918aa38963f42d02623c82{}
impl string_only::Sealed for S_1c9448e108d3aa3501b64441d3b74d2ccf6eb51d291968a9730a28015136607b{}
impl string_only::Sealed for S_21fe9e67644c47e5b4ada921072592c8c39db9b498ceb8ee0f4f3e94a3353a0e{}
impl string_only::Sealed for S_22f314aa77184bd6a8fb87ba95f23c997e394aa48b9ce5045ccb3bd8411e57db{}
impl string_only::Sealed for S_2302daa5f27cb059fe6e9630c61e797ce92eaa51707b82f1b85811f7da881052{}
impl string_only::Sealed for S_239accc2e94555fea1796437aff0202e33857c145755ea50aef3c5b0490b6436{}
impl string_only::Sealed for S_23d06567909fc29950f57befe8b0a4a9d9ca1f629b2c926957dbae4a45f68f8e{}
impl string_only::Sealed for S_240b6fb3ffd8981de9dd8a9a78717e2dc468a0e86efdf16cca4693529947f3a7{}
impl string_only::Sealed for S_251e522e8632403865df012a23c334215d0509644ee370ec8e1f56e1041bdf5c{}
impl string_only::Sealed for S_26b87a435764a3d5b49e5e9ddf7aa21efca856c55e3b6ab7f110717a398afb67{}
impl string_only::Sealed for S_2896d6d827f8713be7bfd57793c69a5276db86dce6571ddf7482457b43b03c97{}
impl string_only::Sealed for S_28f4e6c3bf14f62507edc84f200b27d90ce58d07ad0caf7f9db4a7979a02f678{}
impl string_only::Sealed for S_2924b5fc5d1908f8d544bddbf19dabc6fef0f7830efe9f43ed34edab45e8cac4{}
impl string_only::Sealed for S_29b337fb7b6d539bfe65f5dfcf4c99f6b1d15cbe7cba9d2c809ba1c6b15298c6{}
impl string_only::Sealed for S_2a09fbcefd4fc79fc7bd7dc9e4066b924e35d14793ba2537398478b9aeee5357{}
impl string_only::Sealed for S_2aa7ada81c8d15fb8671e98e48efbd3012ac1f259b272d66c043ba41c34f105b{}
impl string_only::Sealed for S_2fb70f23625ad88e76461e00f38596be87302ac7dd0f8c3fe2b22f6861dea9c3{}
impl string_only::Sealed for S_30e744ee0f3879d4038b3c2c1e4c9306b2fe31bd725fe6b1582cc93dcf6233fe{}
impl string_only::Sealed for S_32fe42bfaceb7a1c8788a162e1cbbb70f21109c386756338b84252cbd7d520bb{}
impl string_only::Sealed for S_3591ae8f796be8f4c6e1f7f257fd3d0486161162bbc8b1a3ad34f16d7ddfda60{}
impl string_only::Sealed for S_35dc5016ab6e8f18718ead70039ec87ad560c5a73e5dec9aa1fdb6c76ab4a584{}
impl string_only::Sealed for S_364ca4ac8f95f074b620c1389bd500c0fc3186cb8a9255beca2b62348b697170{}
impl string_only::Sealed for S_368316c0faa377772e1916a20541b2a6fbdef3a05ea65d1d7145f9f026f15567{}
impl string_only::Sealed for S_36b135492f2a3090c5327a80340db5af63e0a4133e722a06eda51f20287075e9{}
impl string_only::Sealed for S_3822cdb10597068fca1042801fe7e7bd2ba99925335e38e33d05b01033190bad{}
impl string_only::Sealed for S_396d53fd8af63409410071f4d321cfa22ced882eec24f337a081314c60afd870{}
impl string_only::Sealed for S_3a130b6ff9d6bb786470d822676beeffc47da192a3753f50f8b9304ee90e2ebf{}
impl string_only::Sealed for S_3b040c1d5e0f721b0c261edf7061ec4d1371619a07ba350e8ec50a02b709ee4d{}
impl string_only::Sealed for S_3c30bd1985bb04a647c0536ba1d659dfaf2f56e7df08ce04ee4450472a539b1d{}
impl string_only::Sealed for S_3c564a42ab4d2438023e1b2fd97df6511a07d648c2961295290926efa532b313{}
impl string_only::Sealed for S_3d65797516aae4fa4b6bd897fae855fe57f2daee02cebe8f5b4f09f05e4a7269{}
impl string_only::Sealed for S_3f409d4f11de145c412a50a718009df79ff885a07bfe4f2fa701ddf33b2c9165{}
impl string_only::Sealed for S_3fcae673c2d91c41922ef3fb283b023a5ae0db92cd0e1dc0ede58a5c65c96022{}
impl string_only::Sealed for S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b{}
impl string_only::Sealed for S_42a1174ca55409b9a076ce52df3737e117d648ef23780afcadb77fe3502aef9d{}
impl string_only::Sealed for S_42f574d98821e8d90cdcfc8102b610aaf0a5ab47abacfbc8c0d4dce500030eef{}
impl string_only::Sealed for S_4567f6c6243f53174247b064a157bd5bf4ccc60e84d5adbf718a0b94f1f110f2{}
impl string_only::Sealed for S_46bd23d9c8fbf8c0cdc582cc5ae3fe8454d17dd72d86400de04f81b949f2ee03{}
impl string_only::Sealed for S_49b82cda5c3c5a2691a3a9691634dc663399ca9cfc8d9f30ade9f7b991bb9de9{}
impl string_only::Sealed for S_4a132c4321de4c3e6de08428779b3c857fde108406e6881c9250237e650647a3{}
impl string_only::Sealed for S_4d81e68418f14b77bf71a2399ffdd7799ef849dbf2366d526c7556a1971262f3{}
impl string_only::Sealed for S_4e286c0bd9e208be39219b3cf3f1639a3409df79fcafc4f9c1554543350b2dd0{}
impl string_only::Sealed for S_4f2a91df1674ac67599f9835f2d43b0ca94e1e769f6a666ce448ae07ac1d94f7{}
impl string_only::Sealed for S_4fcf6e2a75a822963e449a80b8ec2462d668eefcc4a6173cf1bce5ae79c1b664{}
impl string_only::Sealed for S_5116883a52e62e68d14066354e727b6da3145e75986715581e98b173ce6ba124{}
impl string_only::Sealed for S_533293e0e6ab23117765b4d96614f3f192f7340ffe02f365e24b65997f5bab32{}
impl string_only::Sealed for S_58c160a12ec830590b33f1ea125fc6e36b7a710c8dd76ca80a8275d7a57df0ee{}
impl string_only::Sealed for S_58dd63f9c3254dcbe99b3ea088a5d404b203ca9c72274deab8e09efb5dbd83f1{}
impl string_only::Sealed for S_59bbc60b3a0f5ee4bc8e187d22432888ad5beb217d9b47fe60919c5737e90f0c{}
impl string_only::Sealed for S_59f65ab3c960bc2442b0dbbc786406b913eab6e88cd30874d69f4ddffb43a053{}
impl string_only::Sealed for S_5acef923ee71bc5e25db9887343298cd16c035a802923db872c03dbf8a417caf{}
impl string_only::Sealed for S_5acf10eb2aee4e82590e1da96fd050c130df2b089dce94b31458a86b3b8bb62f{}
impl string_only::Sealed for S_5b0bd6087382bb5815b1831b9e2541e247f6f79d26fd7c3f2710730fd64322d6{}
impl string_only::Sealed for S_5b9d259acc6973c29166116296cc5fe70db8820884091ee10b45e6e9d83c2c15{}
impl string_only::Sealed for S_5c0f4cfc9c66a37211c759c65d6095a9a572622ef64d8c30a08014f95b929989{}
impl string_only::Sealed for S_5c280682393d05a86bc89cdf9daec118e424eeadfb6a4b2668335c979d0e84c3{}
impl string_only::Sealed for S_5c2ea296fc6527b692e16fcff4ae75955ef462228ef891d6a27ad063b197728c{}
impl string_only::Sealed for S_5c8bbba31171835a80157c53737fc2fb926409435b04b18f6d260f3dbe47dbb7{}
impl string_only::Sealed for S_5cf1e8d0a3c84960089fc3d3cd6fe30e30c84b9d5168c1f2903f41eb0c704af5{}
impl string_only::Sealed for S_5e30e9bbf06906379071e6c781b378710b5b8bfa2bc42bb4758da2a93cbd107f{}
impl string_only::Sealed for S_5e3cfaed57bafb4fee17910442ac3c68a8953ddd1fffcf557d522f1917b9f53c{}
impl string_only::Sealed for S_5e6d51ab4dead333d01de74a8cdeb6aa697900ed5081ff3e347062fd18cc96af{}
impl string_only::Sealed for S_5f68a7aca06b4bb6fb8a90ef642c46b393665306ee9cc6268563202fca27b68a{}
impl string_only::Sealed for S_611225c8c24462efe78a3b1c09526c9a865220621cdc53490e5afb0f130668f1{}
impl string_only::Sealed for S_611b27c3e6b3c960212af9f0f676aae65146512ccb9ceab636a95b7eec892659{}
impl string_only::Sealed for S_6550aabe3786593ffbb1766f49ec5d85da7d021fcff54363b445507b24e5f38c{}
impl string_only::Sealed for S_660b96a3639b8562f6c34e81b90d7ac6b6fde3df6cc3374d63e9bf03b110b00c{}
impl string_only::Sealed for S_66211fa825310d0fe5c37d38ba276f5e4113309182273673df01cb2528faef9d{}
impl string_only::Sealed for S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2{}
impl string_only::Sealed for S_6735f9ab2b1f5000e8b164db3e83c251ad881f843742f5d02003419f448dc5d1{}
impl string_only::Sealed for S_691faddd7b5f765ed84361b98922be8d50948ca2cfe6a95ad9e1fb405d32a34c{}
impl string_only::Sealed for S_6a193246962eebc875671451bef00437d6d84dd53afb7b9db6ff13d8dfe536df{}
impl string_only::Sealed for S_6a316dafbde30a6cf7fd0290f5adf135b0a1e7be084ed906067e160e91509eb6{}
impl string_only::Sealed for S_6e7c59316ca95fd437109fb613cd99adf63b94ea43e73c828725c1509a15f468{}
impl string_only::Sealed for S_6eb0524a2f5bf287eb5a60e88cad79f476ac7ca613fc97f58fd9ae77327fc875{}
impl string_only::Sealed for S_7127e2f36172bd9c08e3d0307dcb82f6c390a9c449c8a33c9961e55ad890817a{}
impl string_only::Sealed for S_742dd0876c86e519802260ac9420ca28b2a39a7570738e57cec286a21fdd6427{}
impl string_only::Sealed for S_75557f7514abac4b3ce0ac00848cbe7c0b416e011759c78531c57e2d09d9dd72{}
impl string_only::Sealed for S_76d4a23e369c37b9ded0bc76896b360ce2abbc87e24c4fe01766f3751b597774{}
impl string_only::Sealed for S_76f76ed1ae3f9f0776da3554461fcf7aa9f10029bff519e5f8db681783a9e8e5{}
impl string_only::Sealed for S_775f330599600946ddecf9a0bada6b8c6a4fdce75400373e8fb250f20abb1147{}
impl string_only::Sealed for S_7869283c0d14273f720716309207a8f0c24606d03c679d6b68e656ed8d86241d{}
impl string_only::Sealed for S_78b26b7caa845a31443acc2f10a0bc9873b9e5208a2eac8543a5283dbc49c3e6{}
impl string_only::Sealed for S_7968a63ae22a34e1b7accaba86736bce1bbf20e6fd8c66706aa39ec630695f61{}
impl string_only::Sealed for S_7d6913c66ff478bf7c934c26bddd17b72415f32bedb598c634631839c30314ac{}
impl string_only::Sealed for S_7d96278423bf22380d01a0755fcda7af2c389caf2e64153345467b962a05b780{}
impl string_only::Sealed for S_7f9c352fcf30fb536f10b56edf3e276c33b828a000d9fcd4bc9ec58d6fa11586{}
impl string_only::Sealed for S_7ff0702c471b8b971d2c331e41e8e46deaab325c7887e34a9c30f7ceba55987f{}
impl string_only::Sealed for S_80aac7f54504a63d051aed122e7e7b1ac2c4c864990f072ccac04952b9ffef27{}
impl string_only::Sealed for S_83de6c23768a3f3d45062c2222faf1b857db3f7d181fe29323cb7f73300ca16a{}
impl string_only::Sealed for S_8430038703ae92c8ccc4ad9c95096015026fc05f4a6908488275ca2d109056bc{}
impl string_only::Sealed for S_8755b0e843aa1374c02ead0481664a3022c5fea15950444ee0aa5c2b27737cce{}
impl string_only::Sealed for S_87b5bf3d07683591a2a59339e526d7a2b47251983962809755a57e42511b20c7{}
impl string_only::Sealed for S_87cd3b094b03e54b1c12f24436de69e4bca2ecd57a7fb7efab2d314da3225082{}
impl string_only::Sealed for S_890e72f7822f93dca99f0176cadc0976ca48bb1c0f7fe539e05941f8eacfb7bb{}
impl string_only::Sealed for S_89504f646710aa27cb000d1d7f5ec883b14fe84cc14262f5928a613a31f238a2{}
impl string_only::Sealed for S_8ace718207dd793346ef234f111009a7c60689ac5c9d016af36586b581ca42fd{}
impl string_only::Sealed for S_8e5e3ec026e65e386f7c13cdca57bf8f7802cc5371a60167e7dd4f726ebe99c8{}
impl string_only::Sealed for S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5{}
impl string_only::Sealed for S_8edd9f9a2f1953f1f0c9a70cdc501b339f79401f0e94f893f41e0146ae997428{}
impl string_only::Sealed for S_8f964bf1d3200a2973262ed274457d7cc379c9314a2dd51f22fc435898fe2d7e{}
impl string_only::Sealed for S_913455d583352833649acd90eb53006e464f695d69dc1ff776022b1b9550d619{}
impl string_only::Sealed for S_91965d4c5f7bdb761a9865c0ede104576d129c661a00774850eb5ee1ec11922f{}
impl string_only::Sealed for S_919e95258963e45bdd768399c0f935a4b83084d42ffe6fc009770e028991397f{}
impl string_only::Sealed for S_9350c3e45983639c750cce76e69716abcedd5fcd7584a6b8ff2fa778850afa8f{}
impl string_only::Sealed for S_93b6eab89d32edb913eefdc6c22d304c31d4631938e45d4ab4ccf0a5e547061c{}
impl string_only::Sealed for S_956cf800b881b7a8aac39ddda96b0c454aa4bae77e1053ec99c1837debd9e693{}
impl string_only::Sealed for S_962b47e5574b82806ec011d6ce5774e0d2e7f2ff7fc0d0beef6cef1ad5ced974{}
impl string_only::Sealed for S_9982c77107fc84c3a01ffcc418fc63bcfc463fc1806f5642ef9ef912679d5773{}
impl string_only::Sealed for S_9a16460a76b2e2464593c6ea7b6796274d83be5affb16fd60500eeab9c12ffaa{}
impl string_only::Sealed for S_9e90ac9199a191a660777a223dcf8a88c13b00c4552899d7dc1d47d724b62a9f{}
impl string_only::Sealed for S_a0b158da370aecc7149c3a636238a43261433399ef3115001086c09ce92bf7f3{}
impl string_only::Sealed for S_a126bb29d4747e3aa989488adf1f8278ab38bc3bdf222a4d516a543b953e9800{}
impl string_only::Sealed for S_a355ecc69440cd9cb0f7efa19ef298bce3206e9ab8c98660b8b831eec1f9bb9d{}
impl string_only::Sealed for S_a4226181b332f1e7cbc54d4dda0cf4e3b97144f956dae03d821293807132132d{}
impl string_only::Sealed for S_a4e45d39032fc9551f62524186896e0dfeedd8c050807c79f9b1c0e265e403e6{}
impl string_only::Sealed for S_a69f50eee46e418afc253e05b3768b9e53f8c2beb44287e16aea3f2de18b700f{}
impl string_only::Sealed for S_a8cbf8056767d3da01baff3822e998de0401f1ccd81bec3cd339c0ecacd39131{}
impl string_only::Sealed for S_a91f201a93f492d9ffa739e9e7c02a6e6d28e0cd6afacfdb1274b82f01b822ee{}
impl string_only::Sealed for S_ac9fdb54b49398e40c5486382a85c4e55ea656e234555249e2f968b4d877d904{}
impl string_only::Sealed for S_ad1f6a1cad0a40ef361cad9758025e1674055f2798d345d99f8004e314ecaa14{}
impl string_only::Sealed for S_adea598f730dfa782b9e38dccf785915c80b720ac0357519a1b02efeb466b663{}
impl string_only::Sealed for S_aeeb10b177c5adb49ca5b1b710246a53295ed388fbd62db07d9455e1884f5e63{}
impl string_only::Sealed for S_b081115ed16a01cb30b7d14793a64013c764c6e092f5335fa90d29a01c7585fd{}
impl string_only::Sealed for S_b223f5263a81d3c1b4b41e5736429a4dc9b7f8da550befd6c109e6614359233b{}
impl string_only::Sealed for S_b2c41c1da87ddee3b4f48ca6b2902f861d40e5635054c61a9e2d1b7a709625aa{}
impl string_only::Sealed for S_b309a0134773b80571c2f1bc7e563fdcbd3786fa27e00f66ee7aff1ccd6a8a9e{}
impl string_only::Sealed for S_b4b80f98fbe1265ca12a8cfda4febff6e94d9098a80a90f498bc578165d81f78{}
impl string_only::Sealed for S_b576622fe8bfb3890fb538fe1eb9ac6050c3f6ed2407d239873f80d6acbe073d{}
impl string_only::Sealed for S_ba0f87936a8e76ad23fa9ccb17dda9c1986e4ceaaec226c122a27a46b78bd314{}
impl string_only::Sealed for S_ba86900e0d27c44a415058cd1d94a93a4bf6909b14e1e868905a51513b53811d{}
impl string_only::Sealed for S_bd0adb0f7686a86819b576a195d24d44274f676b36ca9a12af03bc899c5b26ec{}
impl string_only::Sealed for S_be210e74f67120027267abc475df0dfdec16aa5522078b9057df740f09ff395a{}
impl string_only::Sealed for S_be772b96bdf1a59e00d824160e3b2e91e0369e85be3e909ae0ce4ce83e3d07df{}
impl string_only::Sealed for S_bf1750753e72bbadfd15a60f1c8f4fdef126872028fa20a8ac019b603fc63851{}
impl string_only::Sealed for S_bf7a88ca3a8033eb04bee1a6a50ec16d1918022dea868871b4c1f6ff09da837b{}
impl string_only::Sealed for S_c12b1f9c33ad9b9accab52fa75f855cad39cd5251971d4bf7b776cd19bb1b200{}
impl string_only::Sealed for S_c245567cf1543faf6e731158a5b037020df179415e1ee41b736ec03b4c44eed1{}
impl string_only::Sealed for S_c330456e5d61a21f2005f5d7321a9c895317606d3ce08a39297c02853148fca1{}
impl string_only::Sealed for S_c4a65b1f215de805057e9b3bb65e8dc75731b346183deea7b1f3435a2f93574a{}
impl string_only::Sealed for S_c612f65af5874764be593c83fc2bb1186d8ef8a136968c740c1cb611d43898d9{}
impl string_only::Sealed for S_c9680df45a04a31d289589dee59ba91ccf7927d589105ff7a089fdd9a8f9e341{}
impl string_only::Sealed for S_ca2f4dc3c287310fa0ec2be06cd9986efad6bb39b1c81733ca531418f0c3c4d8{}
impl string_only::Sealed for S_ca5f0a3d6ed927a4abe0e5bb225fb763bd85b44755c8cc3fd239801e3fdf5559{}
impl string_only::Sealed for S_cb8a280d1dd79da8a4a3493aff9f43441b4358f75776d7c5e963b79f648a6861{}
impl string_only::Sealed for S_cbadf5f0e598a144ec96a711db741c6f756228e41c19ea080e44e5e730e80163{}
impl string_only::Sealed for S_cbc677b23f5d6a2f1b9299cb25e24024eb853281f72a94d2249e621f86498dbc{}
impl string_only::Sealed for S_cc01241fb837267e097498c5bad2efbd31cc7547473566c55e2495ea52d53585{}
impl string_only::Sealed for S_cce7806ebea2aaa2f59633463f53d6582c817a3d0a516cd385857167273fafd8{}
impl string_only::Sealed for S_cd94b2db8a459d9376730428c827a9844d025bd5fe9716ae2da44c1a82d88420{}
impl string_only::Sealed for S_ce5ddeb111be91a32c8d2a395d7a1d6a167434e10c86a8f0660f02e7da24a467{}
impl string_only::Sealed for S_cec35d191f4a2ca2e8d72e0d763c69a3ab0876b05292f7accca6d7511ab9baf0{}
impl string_only::Sealed for S_d088e8445eb19180db274428cc0f99ffb7335ee88461bcd11597821246346a9a{}
impl string_only::Sealed for S_d26a77d6c7339446821f67bcae2ca730f40740114058cf51ed3e1012f514fab2{}
impl string_only::Sealed for S_d315a6b6e286a6662fb85ddbf3ca21aa9bd84435f2d4e2ff8019ec7038577b30{}
impl string_only::Sealed for S_d31ead649970149dfa3724ceba49c065843f888f8d815a3c60a663ddf832356b{}
impl string_only::Sealed for S_d475874e3266966d598f0769b52f4449f9614cff7886639ef175a088baf03f03{}
impl string_only::Sealed for S_d497b2098500af85f282ed66d7faa24f83eb1bd2e849b83372defbe08d09b74d{}
impl string_only::Sealed for S_d59e52287d1da7adf6d27e43b98593065f3ac08242aba049ec1f7180c4daedfa{}
impl string_only::Sealed for S_d5f3a598f88198e93dab0f2fa15b010573376ae2decf05b23b937d69bc023cc3{}
impl string_only::Sealed for S_d608c76527c1109e766dad7ca7bf1a1ae8543a0bfb4a0bef1448f8d9c393ea35{}
impl string_only::Sealed for S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251{}
impl string_only::Sealed for S_d6f289b8d28a5db2a1bb96b9f184bde4c8e72601edce6f10bbb384995b52ff72{}
impl string_only::Sealed for S_da87cec49bf9fa9cd3e1d89529394835c61463b339c918d476ce2aed9860e593{}
impl string_only::Sealed for S_daab63b34064b8127359da0cad4fc68af781f433304d9e2e9c6d9b539882e17a{}
impl string_only::Sealed for S_daf07c749f08d32fa8da120a9bd98a93bcd9df2df8fd11b9e3caa916ec87a0e8{}
impl string_only::Sealed for S_daf95caddbc5cad78870f8bce374dc97f1d195ca7c064ec0f3a8e441f73a01b2{}
impl string_only::Sealed for S_db44f7fb88e027e9c2e4bcdaf66767d4b212c0dc8ec2a5631c2a1e0ba4641593{}
impl string_only::Sealed for S_dcf8d25e4236f77e4c15c0b03c51c61e25b327be06e400eaf5dd60664ca3f1aa{}
impl string_only::Sealed for S_dd8c1b0ad3072c05649acf1a616f01d00a9d117a848f7476549c0602c0453498{}
impl string_only::Sealed for S_dd9b736eba005beb71603313599789be6795ccf411519d49c83e913f7a30951d{}
impl string_only::Sealed for S_df299fb9369b877a89a3271add35467eee681786abbf01db3056a9b9d2f25b3d{}
impl string_only::Sealed for S_e19f125ad83f6f3e3112272a5d5e9b97fcbd7d0ba427e344044746dc9bb2d8ee{}
impl string_only::Sealed for S_e2a3cb1755990644f65ca31732966444a93078caedc02889dc229f169ef45a70{}
impl string_only::Sealed for S_e879c89d4cc528bb5d63a9b7a487c09ad4f5d8536e33f57659248d1ec5a789f4{}
impl string_only::Sealed for S_e9f85b9ef66350c6790b49ff20bcd88523925e19c09c465f26de0d1a1b915e66{}
impl string_only::Sealed for S_ea2e452fbd548992c5450062bb52426d44f35d2718741ce262e965a6cf0caac9{}
impl string_only::Sealed for S_ead8a09a5892d366fef76ba09f606de741fa5834a95df053abcfc982c67e4843{}
impl string_only::Sealed for S_eb7aa3a98be56e31d18ef2402fc3db511971f8ca5bf8bab2b80ad81af8ca2b58{}
impl string_only::Sealed for S_ecc8f5973dc3b320251caea520d45fabe1b2b8d26caab4c7056381b647a26ed1{}
impl string_only::Sealed for S_ed57be7411e445b330ac66d8c5d4e472a175fc9200ebc8d4a559e643aedce7d7{}
impl string_only::Sealed for S_ed954e41fa3f395cec1efad3a62700fe6cef1c2e7f39e9ac3f32207ee2542fb2{}
impl string_only::Sealed for S_eea00f16c175a2d579a9c825e7ec2f320fc3819c971035c858ae7d331be41d0a{}
impl string_only::Sealed for S_efb9258c33f59f6b4cf107dad6ec033a980afc8d97889b081d0ab4c31a7d70e9{}
impl string_only::Sealed for S_f01907aba60a697bfa0cec7897e516b1ef970316d34d92a3bf995927213fcb9e{}
impl string_only::Sealed for S_f03bd6c6963058577c8d65edfdd3be3e5396fbfa162e9bd1bc82cc55181a5d6e{}
impl string_only::Sealed for S_f107e1ca33f1ee267fa4918d14803932cf89a8cf6249e76535371270646718d6{}
impl string_only::Sealed for S_f1b993379b8846ed8156d0fcfac0a30afceefd067320d355c8e3b6fd44d556f9{}
impl string_only::Sealed for S_f28b4083ffb62d2dab310774c3749a485f63ae03889b4241a9fd70e673d626f1{}
impl string_only::Sealed for S_f548713923151a701eb38f193f66aa64b12651ce06bf09555f9cbde2d0e8815e{}
impl string_only::Sealed for S_f6abf0bd02e60872820b6da842fbfbc3fa243a1373672a372b3de2f9016a18f4{}
impl string_only::Sealed for S_f7a955ac9466f2058257d8165a35b892307068d9ec8cf5bd73a2ca7100b5e027{}
impl string_only::Sealed for S_f84c7290744aa85598bbc4bd0708841937a6eae4fd1ccd8691d907f988f12bcd{}
impl string_only::Sealed for S_fa424aa176746c93182ce5e4f75d367a2af1adfcf1edfab7f8bf38a538fa43ad{}
impl string_only::Sealed for S_fbec22a6285098947f4f42de2001699515202ab76e454bcc1e99d0a68bf9e129{}
impl string_only::Sealed for S_fee157a31faf7952c85c12e0c046d262146911483d994fa9630d7133f70a6b0f{}
impl string_only::Sealed for S_ff131dd11a28e7603a4e17be475c3d8cdb9ced3d0b2421f6344393c3aaf471bc{}
impl string_only::Sealed for crate::contracts::port_access_types_9202801cfc44::T_CuaSystemPermission{}
impl string_only::Sealed for crate::contracts::port_account_1bb35e4b396a::T_McpAccountKind{}
impl string_only::Sealed for crate::contracts::port_agent_7d9cadee3970::T_AgentTerminalErrorCode{}
impl string_only::Sealed for crate::contracts::port_analyzer_3ef7e0b374fe::T_AnalysisMode{}
impl string_only::Sealed for crate::contracts::port_api_56c75594055e::T_ImActivityChange{}
impl string_only::Sealed for crate::contracts::port_api_56c75594055e::T_ImDeliveryMode{}
impl string_only::Sealed for crate::contracts::port_api_key_f922d4853734::T_ApiKeyRejection{}
impl string_only::Sealed for crate::contracts::port_branch_name_bff289a26a8f::T_BranchNameProblem{}
impl string_only::Sealed for crate::contracts::port_capabilities_b7da0e02cbdd::T_ConsoleOperation{}
impl string_only::Sealed for crate::contracts::port_capabilities_b7da0e02cbdd::T_DebuggerOperation{}
impl string_only::Sealed for crate::contracts::port_capabilities_b7da0e02cbdd::T_RuntimeOperation{}
impl string_only::Sealed for crate::contracts::port_capabilities_b7da0e02cbdd::T_SourceOperation{}
impl string_only::Sealed for crate::contracts::port_catalog_99b4c4d1d406::T_OpenInAppPlatform{}
impl string_only::Sealed for crate::contracts::port_chat_settings_0ce554050422::T_CollapseTiming{}
impl string_only::Sealed for crate::contracts::port_chat_settings_0ce554050422::T_FoldedReplies{}
impl string_only::Sealed for crate::contracts::port_chat_settings_0ce554050422::T_LinkOpening{}
impl string_only::Sealed for crate::contracts::port_chat_settings_0ce554050422::T_PerformanceUsageMode{}
impl string_only::Sealed for crate::contracts::port_chat_settings_0ce554050422::T_TranscriptViewMode{}
impl string_only::Sealed for crate::contracts::port_commands_0a48e62c8f3e::T_ClientSourceContentKind{}
impl string_only::Sealed for crate::contracts::port_config_4445681ae373::T_SessionCommandAllow{}
impl string_only::Sealed for crate::contracts::port_config_8a83aada4901::T_ShellDialect{}
impl string_only::Sealed for crate::contracts::port_config_9af5f243f089::T_SessionReferenceErrorCode{}
impl string_only::Sealed for crate::contracts::port_config_d269ecbeb651::T_SessionQueryErrorCode{}
impl string_only::Sealed for crate::contracts::port_connect_protocol_b50ca5520bff::T_ConnectionInteractions{}
impl string_only::Sealed for crate::contracts::port_consent_7942466e425b::T_ConsentMode{}
impl string_only::Sealed for crate::contracts::port_console_93342c619b8c::T_RuntimeConsoleType{}
impl string_only::Sealed for crate::contracts::port_content_12626bb9f4d1::T_AcpContentFailureKind{}
impl string_only::Sealed for crate::contracts::port_control_types_7e6d230e4f1a::T_SubagentDelivery{}
impl string_only::Sealed for crate::contracts::port_coordinator_df9ec5f88eec::T_SessionTelemetryCapture{}
impl string_only::Sealed for crate::contracts::port_crash_report_4b3bd234e55a::T_CrashReportPhase{}
impl string_only::Sealed for crate::contracts::port_crash_report_4b3bd234e55a::T_CrashReportSource{}
impl string_only::Sealed for crate::contracts::port_diagnostic_d283862a6d47::T_McpLocalErrorCode{}
impl string_only::Sealed for crate::contracts::port_diagnostic_d283862a6d47::T_McpToolErrorCode{}
impl string_only::Sealed for crate::contracts::port_domain_0ade74854804::T_GoalErrorCode{}
impl string_only::Sealed for crate::contracts::port_domain_0ade74854804::T_GoalOperation{}
impl string_only::Sealed for crate::contracts::port_endpoint_classification_22c84a71c1f0::T_ViewerEndpointClass{}
impl string_only::Sealed for crate::contracts::port_environment_query_50e6f3372018::T_MissingReason{}
impl string_only::Sealed for crate::contracts::port_error_00a77e0fa810::T_PluginMarketErrorCode{}
impl string_only::Sealed for crate::contracts::port_error_02b61385c1c9::T_WorktreeErrorCode{}
impl string_only::Sealed for crate::contracts::port_error_041b027bc4bc::T_RalphErrorCode{}
impl string_only::Sealed for crate::contracts::port_error_0773ec3d6000::T_StagehandErrorCode{}
impl string_only::Sealed for crate::contracts::port_error_2075a32353ae::T_OfficeToolErrorCode{}
impl string_only::Sealed for crate::contracts::port_error_2152d335995f::T_PluginManagerErrorCode{}
impl string_only::Sealed for crate::contracts::port_error_27680eb3aa7c::T_PlanModeErrorCode{}
impl string_only::Sealed for crate::contracts::port_error_2d80efd39f97::T_CuaDriverErrorCode{}
impl string_only::Sealed for crate::contracts::port_error_41013ff865e5::T_StorageErrorCode{}
impl string_only::Sealed for crate::contracts::port_error_5a8eced668db::T_SubprocessErrorCode{}
impl string_only::Sealed for crate::contracts::port_error_7112e0dfffc3::T_TerminalErrorCode{}
impl string_only::Sealed for crate::contracts::port_error_713e480fd4f9::T_ImageAdmissionErrorCode{}
impl string_only::Sealed for crate::contracts::port_error_78d2b4473c8e::T_WorkspaceDependencyErrorCode{}
impl string_only::Sealed for crate::contracts::port_error_876482762cf7::T_SubagentErrorCode{}
impl string_only::Sealed for crate::contracts::port_error_8e76217d46da::T_SkillErrorCode{}
impl string_only::Sealed for crate::contracts::port_error_a696697df901::T_WorkingDirectoryErrorCode{}
impl string_only::Sealed for crate::contracts::port_error_c57c1281ccb2::T_BrowserSessionErrorCode{}
impl string_only::Sealed for crate::contracts::port_error_cbbeb96a4408::T_DomainErrorCode{}
impl string_only::Sealed for crate::contracts::port_error_fa6bc7d39d11::T_JobErrorCode{}
impl string_only::Sealed for crate::contracts::port_error_ff8e49c652b3::T_ShellEnvErrorCode{}
impl string_only::Sealed for crate::contracts::port_errors_2e825f52ef89::T_EnvironmentErrorCode{}
impl string_only::Sealed for crate::contracts::port_errors_5f8cf15fe26e::T_SshEnvironmentErrorCode{}
impl string_only::Sealed for crate::contracts::port_errors_8d26b93b3f54::T_CodeRunErrorCode{}
impl string_only::Sealed for crate::contracts::port_escalation_c790d1278552::T_EscalationOutcome{}
impl string_only::Sealed for crate::contracts::port_escalation_c790d1278552::T_SandboxEscalationErrorCode{}
impl string_only::Sealed for crate::contracts::port_events_bf7b66757450::T_AnalyticsPreset{}
impl string_only::Sealed for crate::contracts::port_events_bf7b66757450::T_EntryAnalyticsRegion{}
impl string_only::Sealed for crate::contracts::port_events_bf7b66757450::T_OnboardingPage{}
impl string_only::Sealed for crate::contracts::port_events_bf7b66757450::T_SidebarAnalyticsEntry{}
impl string_only::Sealed for crate::contracts::port_events_bf7b66757450::T_SidebarAnalyticsPosition{}
impl string_only::Sealed for crate::contracts::port_fork_ceiling_86cadf8daf5d::T_ForkToolRefusal{}
impl string_only::Sealed for crate::contracts::port_fork_enforcement_c5e3855d313a::T_SourceSessionAccessRefusal{}
impl string_only::Sealed for crate::contracts::port_fork_error_a039ea2c44e7::T_SessionForkErrorCode{}
impl string_only::Sealed for crate::contracts::port_fork_errors_261df282cb45::T_LiveshareForkDeniedCode{}
impl string_only::Sealed for crate::contracts::port_fork_policy_5410ab17e338::T_ForkRefusal{}
impl string_only::Sealed for crate::contracts::port_fork_policy_5410ab17e338::T_ViewerSessionMode{}
impl string_only::Sealed for crate::contracts::port_fork_registry_6c089e878690::T_ForkPromptRefusal{}
impl string_only::Sealed for crate::contracts::port_format_4d4cab4cc98a::T_JsonlCompression{}
impl string_only::Sealed for crate::contracts::port_format_61af71eec0d6::T_ImFormatStyle{}
impl string_only::Sealed for crate::contracts::port_formats_92814179d8e1::T_OfficeFamily{}
impl string_only::Sealed for crate::contracts::port_formats_92814179d8e1::T_OfficeOperationName{}
impl string_only::Sealed for crate::contracts::port_formats_92814179d8e1::T_OfficeToolName{}
impl string_only::Sealed for crate::contracts::port_fsio_54b454e37a77::T_LineEndings{}
impl string_only::Sealed for crate::contracts::port_guard_ac63fff0d692::T_PluginToolErrorCode{}
impl string_only::Sealed for crate::contracts::port_handle_0ea90e7492be::T_SessionAccess{}
impl string_only::Sealed for crate::contracts::port_image_error_6e36199817e2::T_ImageInputErrorCode{}
impl string_only::Sealed for crate::contracts::port_index_016eb8766d3a::T_SessionMessageErrorCode{}
impl string_only::Sealed for crate::contracts::port_index_0f5386d38af1::T_ApprovalPolicy{}
impl string_only::Sealed for crate::contracts::port_index_289f2c51b6fd::T_PtcRuntimeErrorCode{}
impl string_only::Sealed for crate::contracts::port_index_2b147c2c1be6::T_PythonEnvironment{}
impl string_only::Sealed for crate::contracts::port_index_2e0651680c30::T_SessionTitleAutomaticMode{}
impl string_only::Sealed for crate::contracts::port_index_386eddf65a43::T_DshHomeCategory{}
impl string_only::Sealed for crate::contracts::port_index_445cce11aec6::T_SandboxEnforcement{}
impl string_only::Sealed for crate::contracts::port_index_445cce11aec6::T_SandboxMode{}
impl string_only::Sealed for crate::contracts::port_index_445cce11aec6::T_SandboxPreparationErrorCode{}
impl string_only::Sealed for crate::contracts::port_index_59296df0890e::T_SessionTelemetrySeverity{}
impl string_only::Sealed for crate::contracts::port_index_59296df0890e::T_SessionTelemetrySharingStatus{}
impl string_only::Sealed for crate::contracts::port_index_5c78bec4c8a2::T_CompletionDelivery{}
impl string_only::Sealed for crate::contracts::port_index_5ce23e52e2fd::T_LaunchEnvironmentSource{}
impl string_only::Sealed for crate::contracts::port_index_66e1860d0000::T_DeepSeekAuthErrorCode{}
impl string_only::Sealed for crate::contracts::port_index_7ceecac18026::T_MockLlmBehavior{}
impl string_only::Sealed for crate::contracts::port_index_7ceecac18026::T_MockLlmRequestOutcome{}
impl string_only::Sealed for crate::contracts::port_index_a3ca681f490c::T_CompactionTrigger{}
impl string_only::Sealed for crate::contracts::port_index_a3ca681f490c::T_ManualCompactionErrorCode{}
impl string_only::Sealed for crate::contracts::port_index_b404febd6cf2::T_DirectoryPickerErrorCode{}
impl string_only::Sealed for crate::contracts::port_index_bb684124678f::T_OpenAt{}
impl string_only::Sealed for crate::contracts::port_index_be49d0208e61::T_WorkflowErrorCode{}
impl string_only::Sealed for crate::contracts::port_index_be49d0208e61::T_WorkflowEventName{}
impl string_only::Sealed for crate::contracts::port_index_d7de05a04d14::T_ExampleMode{}
impl string_only::Sealed for crate::contracts::port_index_da48d836b6ed::T_LandlockEnforcement{}
impl string_only::Sealed for crate::contracts::port_index_e0ca9a359e66::T_WebAuthPolicy{}
impl string_only::Sealed for crate::contracts::port_index_e0ca9a359e66::T_WebRouteKind{}
impl string_only::Sealed for crate::contracts::port_index_ed505c0d4273::T_FailLoudEvent{}
impl string_only::Sealed for crate::contracts::port_injections_62a2ecb65605::T_IndexInjectionPlacement{}
impl string_only::Sealed for crate::contracts::port_inspect_registry_10067f6789a9::T_InspectErrorCode{}
impl string_only::Sealed for crate::contracts::port_instant_68cf639c17db::T_InstantRejection{}
impl string_only::Sealed for crate::contracts::port_instant_68cf639c17db::T_LocalCalendarRejection{}
impl string_only::Sealed for crate::contracts::port_instant_68cf639c17db::T_TimeZoneRejection{}
impl string_only::Sealed for crate::contracts::port_ipc_45efb80fb371::T_DesktopUpdateFailureKind{}
impl string_only::Sealed for crate::contracts::port_ipc_45efb80fb371::T_DesktopUpdatePreparationFailureKind{}
impl string_only::Sealed for crate::contracts::port_json_schema_826b97b88ad2::T_JsonSchemaType{}
impl string_only::Sealed for crate::contracts::port_linux_scope_selector_759bd9f1b26a::T_LinuxProbeTrigger{}
impl string_only::Sealed for crate::contracts::port_locale_1795b44ceb3d::T_BuiltinCommandName{}
impl string_only::Sealed for crate::contracts::port_locale_1795b44ceb3d::T_SessionCommandsLocale{}
impl string_only::Sealed for crate::contracts::port_mandatory_update_window_7bf334b07175::T_MandatoryUpdateAction{}
impl string_only::Sealed for crate::contracts::port_manifest_253d34a71d76::T_SnapshotPermission{}
impl string_only::Sealed for crate::contracts::port_manifest_253d34a71d76::T_SnapshotPlatform{}
impl string_only::Sealed for crate::contracts::port_manifest_253d34a71d76::T_SnapshotProfile{}
impl string_only::Sealed for crate::contracts::port_manifest_253d34a71d76::T_SnapshotRecording{}
impl string_only::Sealed for crate::contracts::port_manifest_253d34a71d76::T_SnapshotSessionFormatCoverage{}
impl string_only::Sealed for crate::contracts::port_manifest_253d34a71d76::T_SnapshotSessionWriteMode{}
impl string_only::Sealed for crate::contracts::port_media_d313718be4c6::T_ImMediaKind{}
impl string_only::Sealed for crate::contracts::port_merge_e59661ad0d90::T_MergedDecision{}
impl string_only::Sealed for crate::contracts::port_message_8794d8f04901::T_ContextForm{}
impl string_only::Sealed for crate::contracts::port_model_0cb0c690ba55::T_CordisRuntimeSourceKind{}
impl string_only::Sealed for crate::contracts::port_model_b26d376d0d3d::T_KeywordTypeName{}
impl string_only::Sealed for crate::contracts::port_model_b26d376d0d3d::T_MemberVisibility{}
impl string_only::Sealed for crate::contracts::port_model_b26d376d0d3d::T_TypeOperatorName{}
impl string_only::Sealed for crate::contracts::port_model_b26d376d0d3d::T_TypertFace{}
impl string_only::Sealed for crate::contracts::port_native_build_29e577e34db4::T_NativeArchitecture{}
impl string_only::Sealed for crate::contracts::port_native_build_d680ffab7989::T_NativeArchitecture{}
impl string_only::Sealed for crate::contracts::port_native_transport_b35179a2f1fb::T_WindowsTransport{}
impl string_only::Sealed for crate::contracts::port_normalize_2b17248648d1::T_CwdPathMode{}
impl string_only::Sealed for crate::contracts::port_observation_a03fa3b7de88::T_InspectorSourceKind{}
impl string_only::Sealed for crate::contracts::port_onboarding_settings_0ab81bb1d07e::T_OnboardingProcess{}
impl string_only::Sealed for crate::contracts::port_onboarding_settings_0ab81bb1d07e::T_OnboardingPurpose{}
impl string_only::Sealed for crate::contracts::port_onboarding_settings_0ab81bb1d07e::T_OnboardingStep{}
impl string_only::Sealed for crate::contracts::port_owner_authorization_fe7160dc55c6::T_OwnerAuthorizationRefusal{}
impl string_only::Sealed for crate::contracts::port_pairing_types_1331f0a5e694::T_PairingDecision{}
impl string_only::Sealed for crate::contracts::port_pairing_types_1331f0a5e694::T_PairingDecisionResult{}
impl string_only::Sealed for crate::contracts::port_pairing_types_1331f0a5e694::T_PairingStatus{}
impl string_only::Sealed for crate::contracts::port_path_opener_6bbab9daa71f::T_NativeFileManager{}
impl string_only::Sealed for crate::contracts::port_platform_ipc_e21c4f7aaf68::T_PlatformLocale{}
impl string_only::Sealed for crate::contracts::port_policy_978d4136bba4::T_OutputLanguage{}
impl string_only::Sealed for crate::contracts::port_policy_a6593ce182d3::T_FetchableKind{}
impl string_only::Sealed for crate::contracts::port_policy_test_auth_d2a6336c9627::T_DesktopPolicyLoginResult{}
impl string_only::Sealed for crate::contracts::port_presentation_7a79d814faa9::T_ToolCallKind{}
impl string_only::Sealed for crate::contracts::port_presented_f30309e3d4c3::T_PresentedAction{}
impl string_only::Sealed for crate::contracts::port_protocol_39a4072dfc76::T_FilesystemOperation{}
impl string_only::Sealed for crate::contracts::port_provider_10d11285ba47::T_DesktopChannelSource{}
impl string_only::Sealed for crate::contracts::port_provider_10d11285ba47::T_DesktopFeedArch{}
impl string_only::Sealed for crate::contracts::port_provider_10d11285ba47::T_DesktopFeedPlatform{}
impl string_only::Sealed for crate::contracts::port_record_format_dea727220e58::T_SessionLogRecordFormat{}
impl string_only::Sealed for crate::contracts::port_recurrence_691908e01320::T_RecurrenceRejection{}
impl string_only::Sealed for crate::contracts::port_remote_object_5310cce89f91::T_RuntimeRemoteObjectSubtype{}
impl string_only::Sealed for crate::contracts::port_remote_object_5310cce89f91::T_RuntimeRemoteObjectType{}
impl string_only::Sealed for crate::contracts::port_resolve_b9915cfcae3f::T_DirectoryPickerBackendKind{}
impl string_only::Sealed for crate::contracts::port_resolver_82b1bc605dac::T_OpenInAppLaunchOutcome{}
impl string_only::Sealed for crate::contracts::port_row_cff9aa79e140::T_EventCompression{}
impl string_only::Sealed for crate::contracts::port_rpc_6e9f813b52b8::T_ConnectionFetchMethod{}
impl string_only::Sealed for crate::contracts::port_rpc_6e9f813b52b8::T_ConnectionRequestBodyMode{}
impl string_only::Sealed for crate::contracts::port_run_6157e4d5fc20::T_OarFailureCode{}
impl string_only::Sealed for crate::contracts::port_run_7f625cc12b8e::T_CodexPermissionMode{}
impl string_only::Sealed for crate::contracts::port_run_c42408f2c180::T_PermissionPolicy{}
impl string_only::Sealed for crate::contracts::port_runtime_types_10dd3fc7dd12::T_AgentStatus{}
impl string_only::Sealed for crate::contracts::port_runtime_types_10dd3fc7dd12::T_SessionStartSource{}
impl string_only::Sealed for crate::contracts::port_schema_2e0d759ada2f::T_JournalMode{}
impl string_only::Sealed for crate::contracts::port_schema_c45e0b99136d::T_JournalMode{}
impl string_only::Sealed for crate::contracts::port_scoped_repl_9615e0fb6dee::T_ScopedReplBindingKind{}
impl string_only::Sealed for crate::contracts::port_search_core_75ab92d2b9ec::T_SearchErrorCode{}
impl string_only::Sealed for crate::contracts::port_share_api_types_47986477e47d::T_OwnerIdentityState{}
impl string_only::Sealed for crate::contracts::port_share_api_types_47986477e47d::T_ViewerPluginAccess{}
impl string_only::Sealed for crate::contracts::port_shared_tools_35cbd779fabe::T_SharedToolTier{}
impl string_only::Sealed for crate::contracts::port_source_access_ce86f8195452::T_WriteAccessTrigger{}
impl string_only::Sealed for crate::contracts::port_source_types_2bbf93df54c2::T_SourceErrorCode{}
impl string_only::Sealed for crate::contracts::port_sql_5f87959a68b2::T_SqlFile{}
impl string_only::Sealed for crate::contracts::port_sqlite_cb06efa847cb::T_Recovery{}
impl string_only::Sealed for crate::contracts::port_submission_settings_018c89ce1b98::T_BusyEnterBehavior{}
impl string_only::Sealed for crate::contracts::port_task_graph_f0af4548467c::T_TeamTaskGraphViolation{}
impl string_only::Sealed for crate::contracts::port_theme_settings_113712965671::T_FontRole{}
impl string_only::Sealed for crate::contracts::port_theme_settings_113712965671::T_ThemePreference{}
impl string_only::Sealed for crate::contracts::port_transfer_fc88f68f6e76::T_SentSharedTextureSettlement{}
impl string_only::Sealed for crate::contracts::port_tunnel_protocol_ef7581a6b8cd::T_LiveshareCapability{}
impl string_only::Sealed for crate::contracts::port_tunnel_protocol_ef7581a6b8cd::T_LiveshareOwnerPlatform{}
impl string_only::Sealed for crate::contracts::port_types_03120d470f4c::T_ActionCardFence{}
impl string_only::Sealed for crate::contracts::port_types_04f60c995fe8::T_TerminalParty{}
impl string_only::Sealed for crate::contracts::port_types_04f60c995fe8::T_TerminalSandboxMode{}
impl string_only::Sealed for crate::contracts::port_types_081bae69762e::T_CreationSlot{}
impl string_only::Sealed for crate::contracts::port_types_081bae69762e::T_PagePhase{}
impl string_only::Sealed for crate::contracts::port_types_081bae69762e::T_PageVerb{}
impl string_only::Sealed for crate::contracts::port_types_15b7ae7dd4ca::T_BuiltInPresetCopyKey{}
impl string_only::Sealed for crate::contracts::port_types_1a7f56606dc7::T_BindingOrigin{}
impl string_only::Sealed for crate::contracts::port_types_1d5f32c8dc04::T_ConnectionInteractions{}
impl string_only::Sealed for crate::contracts::port_types_1d894d2f058b::T_AnonymousTranslationProvider{}
impl string_only::Sealed for crate::contracts::port_types_1d894d2f058b::T_PaidTranslationProvider{}
impl string_only::Sealed for crate::contracts::port_types_1d894d2f058b::T_TranslationErrorCode{}
impl string_only::Sealed for crate::contracts::port_types_1d894d2f058b::T_TranslationProvider{}
impl string_only::Sealed for crate::contracts::port_types_20bd05c79d7d::T_UserQuestionState{}
impl string_only::Sealed for crate::contracts::port_types_22a48cfd3f08::T_RequestHeaderReason{}
impl string_only::Sealed for crate::contracts::port_types_22a48cfd3f08::T_SessionOrigin{}
impl string_only::Sealed for crate::contracts::port_types_22a48cfd3f08::T_SessionSeedEventState{}
impl string_only::Sealed for crate::contracts::port_types_22a48cfd3f08::T_SurfaceEventType{}
impl string_only::Sealed for crate::contracts::port_types_24fa06bc25ed::T_EnvironmentAuthMechanism{}
impl string_only::Sealed for crate::contracts::port_types_3164ad5b6472::T_FeishuCommand{}
impl string_only::Sealed for crate::contracts::port_types_3164ad5b6472::T_FeishuOperationKind{}
impl string_only::Sealed for crate::contracts::port_types_3164ad5b6472::T_FeishuPhase{}
impl string_only::Sealed for crate::contracts::port_types_364d8633dfbf::T_DeepseekChatImportFailureReason{}
impl string_only::Sealed for crate::contracts::port_types_38b7658d735e::T_BranchUpdateMethod{}
impl string_only::Sealed for crate::contracts::port_types_38b7658d735e::T_ChangeRequestNoun{}
impl string_only::Sealed for crate::contracts::port_types_38b7658d735e::T_ChangeRequestState{}
impl string_only::Sealed for crate::contracts::port_types_38b7658d735e::T_CheckState{}
impl string_only::Sealed for crate::contracts::port_types_38b7658d735e::T_ChecksRollup{}
impl string_only::Sealed for crate::contracts::port_types_38b7658d735e::T_ForgeReviewEvent{}
impl string_only::Sealed for crate::contracts::port_types_38b7658d735e::T_ForgeViewedState{}
impl string_only::Sealed for crate::contracts::port_types_38b7658d735e::T_ForgeViewerFilter{}
impl string_only::Sealed for crate::contracts::port_types_38b7658d735e::T_MergeMethod{}
impl string_only::Sealed for crate::contracts::port_types_38b7658d735e::T_Mergeability{}
impl string_only::Sealed for crate::contracts::port_types_38b7658d735e::T_ReviewDecision{}
impl string_only::Sealed for crate::contracts::port_types_38b7658d735e::T_ReviewVerdict{}
impl string_only::Sealed for crate::contracts::port_types_3a0be6fa5b73::T_TeamMemberPhase{}
impl string_only::Sealed for crate::contracts::port_types_3a0be6fa5b73::T_TeamTaskAction{}
impl string_only::Sealed for crate::contracts::port_types_3a0be6fa5b73::T_TeamTaskStatus{}
impl string_only::Sealed for crate::contracts::port_types_3d3f607382c3::T_PluginPhase{}
impl string_only::Sealed for crate::contracts::port_types_416a1077ad05::T_FeedbackCategory{}
impl string_only::Sealed for crate::contracts::port_types_42297ba14554::T_OfficeLoadingStage{}
impl string_only::Sealed for crate::contracts::port_types_42297ba14554::T_OfficeReconnectTrigger{}
impl string_only::Sealed for crate::contracts::port_types_42297ba14554::T_OfficeRenderBackend{}
impl string_only::Sealed for crate::contracts::port_types_42297ba14554::T_OfficeSelectionFormat{}
impl string_only::Sealed for crate::contracts::port_types_48fa9957668a::T_AccountNotificationEvent{}
impl string_only::Sealed for crate::contracts::port_types_48fa9957668a::T_SignInErrorCode{}
impl string_only::Sealed for crate::contracts::port_types_56941085eb70::T_SessionFormatRecovery{}
impl string_only::Sealed for crate::contracts::port_types_572b2001c98a::T_ShellExpiryPolicy{}
impl string_only::Sealed for crate::contracts::port_types_572b2001c98a::T_ShellProcessStatus{}
impl string_only::Sealed for crate::contracts::port_types_59cb04789618::T_LspOperation{}
impl string_only::Sealed for crate::contracts::port_types_5a676658b5d4::T_TypertFace{}
impl string_only::Sealed for crate::contracts::port_types_5f2a772aae2a::T_DetailFailureReason{}
impl string_only::Sealed for crate::contracts::port_types_5f2a772aae2a::T_NpmFileSource{}
impl string_only::Sealed for crate::contracts::port_types_5fc8b8260df2::T_SpeechAutomaticChoice{}
impl string_only::Sealed for crate::contracts::port_types_5fc8b8260df2::T_SpeechFailureCode{}
impl string_only::Sealed for crate::contracts::port_types_5fc8b8260df2::T_SpeechPreparationStepKind{}
impl string_only::Sealed for crate::contracts::port_types_5fc8b8260df2::T_SpeechUnavailableReason{}
impl string_only::Sealed for crate::contracts::port_types_60e57921adb1::T_ModTier{}
impl string_only::Sealed for crate::contracts::port_types_61db74d5a20e::T_WorkflowAgentOutcome{}
impl string_only::Sealed for crate::contracts::port_types_61db74d5a20e::T_WorkflowStopReason{}
impl string_only::Sealed for crate::contracts::port_types_62812a51278a::T_DocumentRenderer{}
impl string_only::Sealed for crate::contracts::port_types_62812a51278a::T_OfficeConversionFormat{}
impl string_only::Sealed for crate::contracts::port_types_62812a51278a::T_OfficeDocumentExtension{}
impl string_only::Sealed for crate::contracts::port_types_62812a51278a::T_OfficeExtension{}
impl string_only::Sealed for crate::contracts::port_types_62812a51278a::T_OfficeImageInputExtension{}
impl string_only::Sealed for crate::contracts::port_types_62812a51278a::T_OfficeKitErrorCode{}
impl string_only::Sealed for crate::contracts::port_types_62812a51278a::T_OfficeKitPriority{}
impl string_only::Sealed for crate::contracts::port_types_62812a51278a::T_OfficeRecalculationFormat{}
impl string_only::Sealed for crate::contracts::port_types_62812a51278a::T_OfficeWorkbookExtension{}
impl string_only::Sealed for crate::contracts::port_types_63ac6492d75d::T_HookDialect{}
impl string_only::Sealed for crate::contracts::port_types_63ac6492d75d::T_MatcherMode{}
impl string_only::Sealed for crate::contracts::port_types_6d3440691677::T_RemoteConnectionUnavailable{}
impl string_only::Sealed for crate::contracts::port_types_6d3440691677::T_RemoteLoginState{}
impl string_only::Sealed for crate::contracts::port_types_74a68c3e5545::T_GoalActivation{}
impl string_only::Sealed for crate::contracts::port_types_74a68c3e5545::T_GoalPhase{}
impl string_only::Sealed for crate::contracts::port_types_7a84ca127ed7::T_McpAuthorizationReason{}
impl string_only::Sealed for crate::contracts::port_types_7a84ca127ed7::T_McpProbeStage{}
impl string_only::Sealed for crate::contracts::port_types_822f756e8f6c::T_ConnectorAccountPhase{}
impl string_only::Sealed for crate::contracts::port_types_826442b8ae44::T_TypertGatewayErrorCode{}
impl string_only::Sealed for crate::contracts::port_types_8600227458c9::T_CreateWorktreePhase{}
impl string_only::Sealed for crate::contracts::port_types_98187d984ce7::T_PtcProgramFormat{}
impl string_only::Sealed for crate::contracts::port_types_9acae1219813::T_TerminalSignal{}
impl string_only::Sealed for crate::contracts::port_types_9acae1219813::T_TerminalWaitReason{}
impl string_only::Sealed for crate::contracts::port_types_9fe1b17f69a1::T_WecomCommand{}
impl string_only::Sealed for crate::contracts::port_types_9fe1b17f69a1::T_WecomOperationKind{}
impl string_only::Sealed for crate::contracts::port_types_9fe1b17f69a1::T_WecomPhase{}
impl string_only::Sealed for crate::contracts::port_types_a5c1f22c0221::T_VfsEncoding{}
impl string_only::Sealed for crate::contracts::port_types_ab8501ad3776::T_ImageMediaType{}
impl string_only::Sealed for crate::contracts::port_types_abcc7d84842f::T_FsErrorCode{}
impl string_only::Sealed for crate::contracts::port_types_ae49a6996bdd::T_FrameChannelCloseCause{}
impl string_only::Sealed for crate::contracts::port_types_ae49a6996bdd::T_FrameFailureSource{}
impl string_only::Sealed for crate::contracts::port_types_b1838fcc2826::T_InboxTarget{}
impl string_only::Sealed for crate::contracts::port_types_b1ba8df0a5ea::T_ApprovalOutcome{}
impl string_only::Sealed for crate::contracts::port_types_b2deebf88b2a::T_AuthKind{}
impl string_only::Sealed for crate::contracts::port_types_b2deebf88b2a::T_DraftProblem{}
impl string_only::Sealed for crate::contracts::port_types_b2deebf88b2a::T_Transport{}
impl string_only::Sealed for crate::contracts::port_types_bc0471a62bde::T_LlmModelBadgeTone{}
impl string_only::Sealed for crate::contracts::port_types_bc0471a62bde::T_SystemPromptUpdate{}
impl string_only::Sealed for crate::contracts::port_types_bc0471a62bde::T_ToolUpdate{}
impl string_only::Sealed for crate::contracts::port_types_bff8ad47a5fd::T_SessionPendingInput{}
impl string_only::Sealed for crate::contracts::port_types_c8ea09545682::T_MarketInstallationStatus{}
impl string_only::Sealed for crate::contracts::port_types_c8ea09545682::T_PluginDetailOrigin{}
impl string_only::Sealed for crate::contracts::port_types_cc1f16e3279f::T_SdkRunStatus{}
impl string_only::Sealed for crate::contracts::port_types_ce4368d107fe::T_AuthorizationSettlement{}
impl string_only::Sealed for crate::contracts::port_types_ce4368d107fe::T_AuthorizationStatus{}
impl string_only::Sealed for crate::contracts::port_types_cf1e3fe8b033::T_InstallSpecKind{}
impl string_only::Sealed for crate::contracts::port_types_cf1e3fe8b033::T_PluginInspectProblem{}
impl string_only::Sealed for crate::contracts::port_types_cf1e3fe8b033::T_PluginInstallFailureKind{}
impl string_only::Sealed for crate::contracts::port_types_cf1e3fe8b033::T_PluginUpdateStep{}
impl string_only::Sealed for crate::contracts::port_types_cf1e3fe8b033::T_ReadOnlyReason{}
impl string_only::Sealed for crate::contracts::port_types_cf1e3fe8b033::T_RestartReason{}
impl string_only::Sealed for crate::contracts::port_types_cf812e508f36::T_CordisDynamicRunMode{}
impl string_only::Sealed for crate::contracts::port_types_cf812e508f36::T_CordisInspectPlatform{}
impl string_only::Sealed for crate::contracts::port_types_cf812e508f36::T_CordisRunStatus{}
impl string_only::Sealed for crate::contracts::port_types_cf812e508f36::T_RequestRunOutcome{}
impl string_only::Sealed for crate::contracts::port_types_d5014f957f21::T_DingtalkCommand{}
impl string_only::Sealed for crate::contracts::port_types_d5014f957f21::T_DingtalkOperationKind{}
impl string_only::Sealed for crate::contracts::port_types_d5014f957f21::T_DingtalkPhase{}
impl string_only::Sealed for crate::contracts::port_types_d9cc9e3bc522::T_TencentMeetingCommand{}
impl string_only::Sealed for crate::contracts::port_types_d9cc9e3bc522::T_TencentMeetingOperationKind{}
impl string_only::Sealed for crate::contracts::port_types_d9cc9e3bc522::T_TencentMeetingPhase{}
impl string_only::Sealed for crate::contracts::port_types_da625b3bf17f::T_MessageFeedbackRating{}
impl string_only::Sealed for crate::contracts::port_types_eae90564a431::T_ForgeDiffStatus{}
impl string_only::Sealed for crate::contracts::port_types_eae90564a431::T_ForgeFileLayer{}
impl string_only::Sealed for crate::contracts::port_types_eae90564a431::T_ForgeWorktreeBlocker{}
impl string_only::Sealed for crate::contracts::port_types_eae90564a431::T_ForgeWorktreeWaiting{}
impl string_only::Sealed for crate::contracts::port_types_ebb7331d5690::T_SynthesisFailureCode{}
impl string_only::Sealed for crate::contracts::port_types_ebb7331d5690::T_SynthesisUnavailableReason{}
impl string_only::Sealed for crate::contracts::port_types_f51b93a0f430::T_SessionAvailability{}
impl string_only::Sealed for crate::contracts::port_types_f51b93a0f430::T_SessionEventSurface{}
impl string_only::Sealed for crate::contracts::port_types_f5a9ad9efdcf::T_SubprocessTerminalSignal{}
impl string_only::Sealed for crate::contracts::port_types_fa781a09cfa5::T_DeepSeekApiKeyHeader{}
impl string_only::Sealed for crate::contracts::port_types_fa781a09cfa5::T_DeepSeekAuthBilling{}
impl string_only::Sealed for crate::contracts::port_types_fa781a09cfa5::T_DeepSeekAuthKind{}
impl string_only::Sealed for crate::contracts::port_types_fd6afd7962d7::T_JobSettleCause{}
impl string_only::Sealed for crate::contracts::port_update_journal_eb7898a75036::T_DesktopUpdateJournalAction{}
impl string_only::Sealed for crate::contracts::port_view_2419c3ad2d56::T_JobChannel{}
impl string_only::Sealed for crate::contracts::port_view_2419c3ad2d56::T_JobStatus{}
impl string_only::Sealed for crate::contracts::port_viewer_access_policy_518a9fd6884e::T_ReaderWriteAction{}
impl string_only::Sealed for crate::contracts::port_viewer_states_b915343e8d2d::T_ViewerState{}
impl string_only::Sealed for crate::contracts::port_viewer_states_b915343e8d2d::T_ViewerStateReach{}
impl string_only::Sealed for crate::contracts::port_welcome_api_c528f07d6440::T_WelcomeNotice{}
impl string_only::Sealed for crate::contracts::port_windows_host_31590c9442e9::T_WindowsHost{}

pub mod port_desktop_publish_5feed7cd2708;
pub mod port_release_336c5fde8657;
pub mod port_update_cleanup_log_12fc93219711;
pub mod port_fetchers_872f4ea69c51;
pub mod port_packages_21a8ad309533;
pub mod port_generate_8bbfd9bc78ed;
pub mod port_sources_9ecdc296998a;
pub mod port_metadata_2e26aa018653;
pub mod port_types_7f323fe93dec;
pub mod port_types_204fb3930965;
pub mod port_types_fa781a09cfa5;
pub mod port_types_826442b8ae44;
pub mod port_agent_1c5f5becb3f4;
pub mod port_listener_f396f550dc7e;
pub mod port_types_bff8ad47a5fd;
pub mod port_index_a7bd09005718;
pub mod port_types_bc0471a62bde;
pub mod port_types_2fed42d94585;
pub mod port_index_e01f770d92a5;
pub mod port_service_f7aed47890bd;
pub mod port_profile_8e680696709e;
pub mod port_install_failure_75a3418ee6ab;
pub mod port_index_59c8742e1990;
pub mod port_operations_9cffff01d846;
pub mod port_plugin_reference_325dd64ea2ab;
pub mod port_run_tree_7c0ca6712459;
pub mod port_types_cf1e3fe8b033;
pub mod port_versions_8775ea9e74ea;
pub mod port_index_f4cf37449339;
pub mod port_parse_1854d480308e;
pub mod port_types_c8ea09545682;
pub mod port_startup_d4d4b2994b5d;
pub mod port_rpc_6e9f813b52b8;
pub mod port_index_a4ccdb39b4de;
pub mod port_types_78e7381fff4c;
pub mod port_recovery_config_ea88b32a1ae1;
pub mod port_types_6887dcff8206;
pub mod port_types_ab8501ad3776;
pub mod port_locale_settings_2f8067816ed4;
pub mod port_index_192f38ef78c9;
pub mod port_index_d3e805d51884;
pub mod port_types_6d3440691677;
pub mod port_index_756d7ec821d7;
pub mod port_types_7dcb99b2afff;
pub mod port_native_1cad0a76e2a9;
pub mod port_persistence_9bd9be942821;
pub mod port_binding_803ba471b648;
pub mod port_index_8dd368c8952f;
pub mod port_types_31ba9cd5e480;
pub mod port_chat_settings_0ce554050422;
pub mod port_index_c10262999edf;
pub mod port_types_822f756e8f6c;
pub mod port_index_2e79a0425232;
pub mod port_types_7384b490341f;
pub mod port_index_79faaaa299c2;
pub mod port_types_4737869f057c;
pub mod port_index_3cc073034447;
pub mod port_index_7cfa455f7444;
pub mod port_types_89b5da8e5aa2;
pub mod port_index_3eaf63c3723d;
pub mod port_index_c4f33a5a5d1c;
pub mod port_types_080aa40497dc;
pub mod port_executor_36729e90edd2;
pub mod port_index_35de6c036bde;
pub mod port_types_77867c68700d;
pub mod port_runtime_types_10dd3fc7dd12;
pub mod port_preparation_834ad5c443fd;
pub mod port_types_37b867d238c3;
pub mod port_index_57024dcf225b;
pub mod port_contracts_1ec37cc93711;
pub mod port_json_schema_826b97b88ad2;
pub mod port_types_5604d20d437f;
pub mod port_index_e56eb8679d23;
pub mod port_locate_79065c6b88b3;
pub mod port_chain_0ce1efb689e4;
pub mod port_types_60e57921adb1;
pub mod port_elements_8e696f588fe2;
pub mod port_index_d4fcf959ce6e;
pub mod port_surfaces_fd75bbb77bd2;
pub mod port_testing_3a694efc5b47;
pub mod port_index_40e4c86ab7de;
pub mod port_states_0e80b53ba664;
pub mod port_types_42297ba14554;
pub mod port_index_93a0ba880c52;
pub mod port_connection_dff794c9b25b;
pub mod port_protocol_89729a06b494;
pub mod port_worker_loop_cfb2f4ea626f;
pub mod port_graphql_35547a5da2bb;
pub mod port_types_38b7658d735e;
pub mod port_index_5f5cf3e13fbb;
pub mod port_mutation_e0c6e79a2a7c;
pub mod port_api_5fc9a7707045;
pub mod port_index_15121e90ac94;
pub mod port_forwarder_8629126b2867;
pub mod port_events_e4aac02416c3;
pub mod port_types_63ac6492d75d;
pub mod port_index_0176ce5c2235;
pub mod port_runner_980ad9de10d0;
pub mod port_api_56c75594055e;
pub mod port_model_0cb0c690ba55;
pub mod port_plugin_6957120dccef;
pub mod port_observation_a03fa3b7de88;
pub mod port_ids_ad921bc4de48;
pub mod port_frames_564a31419d79;
pub mod port_console_frames_666382710a96;
pub mod port_frames_9f895eeb7b91;
pub mod port_index_31b89c306990;
pub mod port_json_09a4a81a199a;
pub mod port_console_93342c619b8c;
pub mod port_remote_object_5310cce89f91;
pub mod port_object_reference_49986165e9b6;
pub mod port_ids_35ce3215556e;
pub mod port_errors_4e5a8234812e;
pub mod port_ids_3b62ccdb4536;
pub mod port_commands_7a1c002ba341;
pub mod port_operations_e171ed3884d6;
pub mod port_property_fee607f1b131;
pub mod port_commands_0a48e62c8f3e;
pub mod port_sources_c8b57851be57;
pub mod port_codec_259a19e0ee2b;
pub mod port_frames_fbfcc3880b88;
pub mod port_commands_a7f34f1bc025;
pub mod port_realm_c02bdd1ebc97;
pub mod port_hub_4e95ce693a44;
pub mod port_runtime_rpc_b091720d9a4b;
pub mod port_object_table_e43009307050;
pub mod port_ids_1a45daffca95;
pub mod port_realm_dfb27f01b54d;
pub mod port_protocol_ece7290f6bac;
pub mod port_cordis_store_afa21faa7f74;
pub mod port_values_3121668a9568;
pub mod port_bridge_89cfc66fbb18;
pub mod port_tunnel_protocol_ef7581a6b8cd;
pub mod port_bundle_titles_d8e353a288b0;
pub mod port_fork_enforcement_c5e3855d313a;
pub mod port_fork_registry_6c089e878690;
pub mod port_owner_host_claim_4c1b33316ae3;
pub mod port_owner_http_routes_3d5193ae43c3;
pub mod port_relay_fetch_f0eb4e6daca6;
pub mod port_shareable_catalog_79445a9963d8;
pub mod port_shared_tools_35cbd779fabe;
pub mod port_viewer_capability_selection_a7f69098f52e;
pub mod port_share_api_types_47986477e47d;
pub mod port_pending_rpc_9aa4a38fa249;
pub mod port_viewer_channel_5b22db812a47;
pub mod port_request_2fe7cecc32d9;
pub mod port_index_e31f43468db5;
pub mod port_session_363d515719be;
pub mod port_index_445cce11aec6;
pub mod port_index_11cc3fe0d462;
pub mod port_types_1d894d2f058b;
pub mod port_als_runtime_87759757307a;
pub mod port_index_13f58105014b;
pub mod port_frames_36d5da625e5c;
pub mod port_module_loader_f975b5c9dec4;
pub mod port_synthetic_http_bd7834b66fe6;
pub mod port_types_a5c1f22c0221;
pub mod port_child_process_247f54895f58;
pub mod port_http_312734b545fe;
pub mod port_module_8cc78bdcbf0c;
pub mod port_protocol_39a4072dfc76;
pub mod port_xdg_open_8e5ae619f291;
pub mod port_types_61e33aa33dea;
pub mod port_worker_host_b3b57a60c6b2;
pub mod port_index_8c976708eafd;
pub mod port_types_da625b3bf17f;
pub mod port_types_7c3258ac10f5;
pub mod port_index_2948372ad66b;
pub mod port_index_47e9a065b34b;
pub mod port_index_27d72ffa8b1b;
pub mod port_types_fd6afd7962d7;
pub mod port_view_2419c3ad2d56;
pub mod port_index_86ef509ef3c2;
pub mod port_listing_f9e2bc4fd4c8;
pub mod port_index_3681d0f128ea;
pub mod port_listing_config_347d0afdc454;
pub mod port_message_8794d8f04901;
pub mod port_surface_projection_c1956a31acc6;
pub mod port_connection_d408ccc9fde0;
pub mod port_index_615f4f000313;
pub mod port_instance_caf12aa1741a;
pub mod port_protocol_eb2969ac2300;
pub mod port_types_5e546c23ad9f;
pub mod port_types_7a84ca127ed7;
pub mod port_index_0491e7eb9435;
pub mod port_composition_inventory_5c1772f0ca32;
pub mod port_preset_628c373b145d;
pub mod port_index_83fa484f7257;
pub mod port_scoped_repl_9615e0fb6dee;
pub mod port_types_caa3b1a7b71b;
pub mod port_api_52caa871831e;
pub mod port_types_ffd36aa1e0a0;
pub mod port_index_5fb344208cd3;
pub mod port_index_bb684124678f;
pub mod port_corpus_b1f2a2023d87;
pub mod port_types_f51b93a0f430;
pub mod port_types_22a48cfd3f08;
pub mod port_types_3c6919c1ca5e;
pub mod port_index_66febac0ccfb;
pub mod port_types_222ef568d33f;
pub mod port_index_299f17e297b1;
pub mod port_errors_9433e41f428d;
pub mod port_index_df3d5925afb1;
pub mod port_index_130751401373;
pub mod port_index_85d6c2cd071a;
pub mod port_index_0b331e1f2a9b;
pub mod port_cleanup_337be7947d6f;
pub mod port_index_c786721ea324;
pub mod port_events_3d18d529909d;
pub mod port_child_agent_c2b2a2393172;
pub mod port_control_types_7e6d230e4f1a;
pub mod port_index_187801c1e901;
pub mod port_model_selection_settings_f8888e79e7a3;
pub mod port_model_selection_34b465487ef7;
pub mod port_preset_selection_9d763c533a98;
pub mod port_linux_execve_50db2cfa2e6e;
pub mod port_linux_scope_selector_759bd9f1b26a;
pub mod port_linux_scope_e37c064a0e15;
pub mod port_output_fafaabd506ae;
pub mod port_remote_mock_3888cfa38423;
pub mod port_index_912bbfcaf6d7;
pub mod port_log_aed973b634d1;
pub mod port_suite_af70953567f0;
pub mod port_build_output_guard_231caa2c5e13;
pub mod port_emitter_d3fa3693e216;
pub mod port_index_861eb36a8343;
pub mod port_workspace_a513283786b3;
pub mod port_worker_eb097b571d27;
pub mod port_types_985b0253175b;
pub mod port_index_544e5c853a7d;
pub mod port_index_4ff9a6dfecd2;
pub mod port_recurrence_691908e01320;
pub mod port_index_dfaccae73ba7;
pub mod port_index_80906a49cb64;
pub mod port_index_e9c3b90286a2;
pub mod port_types_d7466113a74f;
pub mod port_index_843c76abeb10;
pub mod port_types_b9f0ccb9f2d4;
pub mod port_types_61db74d5a20e;
pub mod port_index_2804579de1af;
pub mod port_index_be49d0208e61;
pub mod port_types_b1342d00b156;
pub mod port_types_7327b40c52d1;
pub mod port_manifest_5b0b22d74ad6;
pub mod port_types_925bb96cb1df;
pub mod port_pairing_types_1331f0a5e694;
pub mod port_types_07172952a888;
pub mod port_types_d5014f957f21;
pub mod port_types_3164ad5b6472;
pub mod port_types_d9cc9e3bc522;
pub mod port_types_9fe1b17f69a1;
pub mod port_error_codes_04a046978a2f;
pub mod port_types_ae49a6996bdd;
pub mod port_control_f66609f46662;
pub mod port_debugger_e8d9cd2f5cf0;
pub mod port_types_3d3f607382c3;
pub mod port_client_da17b1f31abd;
pub mod port_types_74a68c3e5545;
pub mod port_types_f6f9bbd05c16;
pub mod port_client_39876c72691e;
pub mod port_types_8ec5b8d2ed94;
pub mod port_client_d6f3a5e45571;
pub mod port_types_3adb5b6692b1;
pub mod port_client_d7947b7ebe4b;
pub mod port_types_8d16f0441336;
pub mod port_client_1130ab5f5e76;
pub mod port_client_4b1fb841c706;
pub mod port_types_b14ec194bcd8;
pub mod port_client_9fb7eb83b1c1;
pub mod port_types_76a839e262e4;
