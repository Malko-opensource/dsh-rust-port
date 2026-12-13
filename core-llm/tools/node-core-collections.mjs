import ts from 'typescript';
import {units} from './language.mjs';

const K=ts.SyntaxKind;
function signature(type) {
  if(!type)return;
  if(ts.isTypeReferenceNode(type)&&ts.isIdentifier(type.typeName)&&type.typeName.text==='ReadonlySet'&&
     type.typeArguments?.length===1&&type.typeArguments[0].kind===K.StringKeyword)return 'set';
  if(ts.isTypeOperatorNode(type)&&type.operator===K.ReadonlyKeyword&&ts.isArrayTypeNode(type.type)&&
     type.type.elementType.kind===K.StringKeyword)return 'array';
}
function bindings(tree,ambient) {
  if(tree.parseDiagnostics.length)return;
  const out=[];
  for(const st of tree.statements){
    if(!ts.isVariableStatement(st)||(st.declarationList.flags&ts.NodeFlags.BlockScoped)!==ts.NodeFlags.Const||
      !st.modifiers?.some(m=>m.kind===K.ExportKeyword)||st.modifiers.some(m=>m.kind!==K.ExportKeyword&&!(ambient&&m.kind===K.DeclareKeyword)))return;
    for(const d of st.declarationList.declarations){
      const name=d.name?.text,kind=signature(d.type);
      if(!ts.isIdentifier(d.name)||!/^[A-Z][A-Z0-9_]*$/.test(name)||!kind||out.some(v=>v.name===name))return;
      if(ambient){if(d.initializer)return;out.push({name,kind});continue;}
      let list=d.initializer;
      if(kind==='set'){
        if(!list||!ts.isNewExpression(list)||!ts.isIdentifier(list.expression)||list.expression.text!=='Set'||
           list.typeArguments||list.arguments?.length!==1)return;
        list=list.arguments[0];
      }
      if(!list||!ts.isArrayLiteralExpression(list)||!list.elements.every(ts.isStringLiteralLike))return;
      out.push({name,kind,values:list.elements.map(s=>units(s.text))});
    }
  }
  return out;
}
const type=v=>v.kind==='set'?'ReadonlyStringSet':'ReadonlyArray<WireText>';
export function compileCollections(file,declaration){
  if(!declaration)return;
  const items=bindings(file,false),surface=bindings(ts.createSourceFile('public.d.ts',declaration,99,true),true);
  if(!items||!items.some(v=>v.kind==='array')||!items.some(v=>v.kind==='set')||
     JSON.stringify(items.map(({name,kind})=>({name,kind})))!==JSON.stringify(surface))return;
  const rust=['#![allow(non_snake_case)]','use crate::public_types::{MaybeMissing,NativeArray,ReadonlyArray};',
    'use crate::wire::WireText;','use super::{StringSet,ReadonlyStringSet};','pub struct Realm {',
    ...items.map(v=>'    binding_'+v.name+': '+type(v)+','),'}','impl Default for Realm {','    fn default()->Self { Self {',
    ...items.map(v=>'        binding_'+v.name+': '+(v.kind==='set'?'StringSet::new(vec![':'NativeArray::new(vec![')+
      v.values.map(u=>v.kind==='set'?'WireText(vec!['+u+'])':'MaybeMissing::Present(WireText(vec!['+u+']))').join(',')+
      ']).readonly(),'),'    }}','}','impl Realm {',
    ...items.map(v=>'    pub fn get_'+v.name+'(&self)->'+type(v)+' { self.binding_'+v.name+'.clone() }'),'}',''].join('\n');
  return {whole:true,rust,collections:items.map(({name,kind})=>({name,kind})),functions:[],constants:[]};
}
export function collectionReexports(statement,tree,owner,module){
  if(!ts.isExportDeclaration(statement)||statement.attributes||!statement.exportClause||!ts.isNamedExports(statement.exportClause))return [];
  return statement.exportClause.elements.flatMap(e=>{
    const name=(e.propertyName??e.name).text;
    return module.collections.some(v=>v.name===name)?[{owner,export:name,local:e.name.text,specifier:statement.moduleSpecifier.text,
      emittedStart:e.getStart(tree),emittedEnd:e.end,kind:'reexport'}]:[];
  });
}
export function attachCollections(row){
  for(const [i,site] of row.consumers.entries()) {
    site.symbol='import_'+i+'_'+site.emittedStart;
    row.rust+='pub fn '+site.symbol+'(realm:&Realm)->'+type(row.collections.find(v=>v.name===site.export))+' { realm.get_'+site.export+'() }\n';
  }
}

// A JS Set iterator remains live through deletion, reinsertion, and clear. Keep slots so its
// cursor cannot skip or re-read unrelated values when an alias mutates the collection.
export const collectionSupport=`
#[derive(Clone)]
pub struct ReadonlyStringSet(StringSet);
impl ReadonlyStringSet {
    pub fn has(&self,key:&[u16])->bool { self.0.has(key) }
    pub fn size(&self)->usize { self.0.size() }
    pub fn keys(&self)->StringSetIter { self.0.keys() }
    pub fn values(&self)->StringSetIter { self.0.values() }
    pub fn entries(&self)->impl Iterator<Item=(crate::wire::WireText,crate::wire::WireText)> { self.0.entries() }
    pub fn for_each<E>(&self,mut visit:impl FnMut(&crate::wire::WireText,&crate::wire::WireText,&Self)->Result<(),E>)->Result<(),E>{
        self.0.for_each(|value,key,_|visit(value,key,self))
    }
    pub fn same_set(&self,other:&Self)->bool { self.0.same_set(&other.0) }
    // Explicit JS object access preserves mutable aliases of an object viewed through ReadonlySet.
    pub fn as_js_object(&self)->StringSet { self.0.clone() }
}
#[derive(Clone)]
pub struct StringSet(std::rc::Rc<std::cell::RefCell<StringSetState>>);
#[derive(Default)]
struct StringSetState { slots:Vec<Option<crate::wire::WireText>>, iterators:usize }
impl StringSet {
    pub fn new(values: Vec<crate::wire::WireText>) -> Self {
        let set=Self(std::rc::Rc::default());
        for value in values { set.add(value); }
        set
    }
    pub fn readonly(&self)->ReadonlyStringSet { ReadonlyStringSet(self.clone()) }
    pub fn same_set(&self, other:&Self)->bool { std::rc::Rc::ptr_eq(&self.0,&other.0) }
    pub fn size(&self)->usize { self.0.borrow().slots.iter().flatten().count() }
    pub fn has(&self, key:&[u16])->bool { self.0.borrow().slots.iter().flatten().any(|v|v.0==key) }
    pub fn add(&self, value:crate::wire::WireText)->Self {
        if !self.has(&value.0) { self.0.borrow_mut().slots.push(Some(value)); } self.clone()
    }
    pub fn delete(&self, key:&[u16])->bool {
        let mut state=self.0.borrow_mut();
        let Some(index)=state.slots.iter().position(|s|s.as_ref().is_some_and(|v|v.0==key)) else { return false; };
        if state.iterators==0 { state.slots.remove(index); } else { state.slots[index]=None; }
        true
    }
    pub fn clear(&self) {
        let mut state=self.0.borrow_mut();
        if state.iterators==0 { state.slots.clear(); } else { state.slots.fill(None); }
    }
    pub fn values(&self)->StringSetIter {
        self.0.borrow_mut().iterators+=1;
        StringSetIter {set:Some(self.clone()), index:0}
    }
    pub fn keys(&self)->StringSetIter { self.values() }
    pub fn entries(&self)->impl Iterator<Item=(crate::wire::WireText,crate::wire::WireText)> {
        self.values().map(|value|(value.clone(),value))
    }
    pub fn for_each<E>(&self,mut visit:impl FnMut(&crate::wire::WireText,&crate::wire::WireText,&Self)->Result<(),E>)->Result<(),E>{
        for value in self.values() { visit(&value,&value,self)?; } Ok(())
    }
}
pub struct StringSetIter { set:Option<StringSet>,index:usize }
impl StringSetIter {
    fn finish(&mut self) {
        if let Some(set)=self.set.take() {
            let mut state=set.0.borrow_mut(); state.iterators-=1;
            if state.iterators==0 { state.slots.retain(Option::is_some); }
        }
    }
}
impl Drop for StringSetIter { fn drop(&mut self) { self.finish(); } }
impl Iterator for StringSetIter {
    type Item=crate::wire::WireText;
    fn next(&mut self)->Option<Self::Item> {
        let set=self.set.as_ref()?;
        let state=set.0.borrow();
        while self.index<state.slots.len() {
            let item=state.slots[self.index].clone(); self.index+=1; if item.is_some(){return item}
        }
        drop(state); self.finish(); None
    }
}
`;
