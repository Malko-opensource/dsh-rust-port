import ts from 'typescript';
import {binding} from './electron-forwarding-shape.mjs';
import {units} from './language.mjs';
import {id,need} from './node-core-frozen-types.mjs';
const K=ts.SyntaxKind,readonly=n=>n.modifiers?.length===1&&n.modifiers[0].kind===K.ReadonlyKeyword;
const key=s=>'&['+units(s).join(',')+']';
const rustType=t=>t.kind==='text'?'crate::wire::WireText':t.kind==='container'?'super::JsonContainer':t.rust;
function structure(f,ambient){
  const decls=f.statements.filter(s=>!ts.isImportDeclaration(s));need(decls.length===1&&f.statements.filter(ts.isImportDeclaration).every(s=>s.importClause?.isTypeOnly&&!s.attributes));
  const d=decls[0];need(ts.isClassDeclaration(d)&&id(d.name)&&!d.heritageClauses&&!d.typeParameters&&
    d.modifiers?.some(m=>m.kind===K.ExportKeyword)&&d.modifiers.every(m=>m.kind===K.ExportKeyword||ambient&&m.kind===K.DeclareKeyword));
  const constructors=d.members.filter(ts.isConstructorDeclaration),indices=d.members.filter(ts.isIndexSignatureDeclaration),props=d.members.filter(ts.isPropertyDeclaration);
  need(constructors.length===1&&indices.length===1&&props.length&&d.members.length===props.length+2);
  const index=indices[0],ctor=constructors[0];need(readonly(index)&&index.parameters.length===1&&index.parameters[0].type?.kind===K.StringKeyword);
  need(!ctor.modifiers?.length&&!ctor.typeParameters&&ctor.parameters.length===props.length&&!!ctor.body!==ambient);
  need(ctor.parameters.every(p=>id(p.name)&&p.type&&!p.questionToken&&!p.dotDotDotToken&&!p.initializer&&!p.modifiers?.length));
  need(new Set(ctor.parameters.map(p=>p.name.text)).size===props.length);
  need(props.every(p=>id(p.name)&&p.type&&readonly(p)&&!p.questionToken&&!p.exclamationToken&&!p.initializer&&
    !['constructor','__proto__','prototype','toString','valueOf','hasOwnProperty'].includes(p.name.text)));
  need(new Set(props.map(p=>p.name.text)).size===props.length);
  return {d,ctor,props,index};
}
export function compileFrozen(tree,checker,declaration,typeGraph){
  need(declaration);const src=structure(tree,false),dts=ts.createSourceFile('module.d.ts',declaration,99,true),out=structure(dts,true);
  const spelling=n=>ts.createPrinter({removeComments:true}).printNode(ts.EmitHint.Unspecified,n,n.getSourceFile()).replace(/[\s;,]/g,'');
  // The accepted type grammar has no string-literal expressions. Whitespace and member separators are immaterial.
  const surface=s=>[s.d.name.text,spelling(s.index.type),s.props.map(p=>[p.name.text,spelling(p.type)]),s.ctor.parameters.map(p=>[p.name.text,spelling(p.type)])];
  const imports=f=>f.statements.filter(ts.isImportDeclaration).flatMap(s=>{
    const c=s.importClause;need(c?.isTypeOnly&&!c.name&&c.namedBindings&&ts.isNamedImports(c.namedBindings));
    return c.namedBindings.elements.map(e=>[s.moduleSpecifier.text,(e.propertyName??e.name).text,e.name.text]);
  });
  need(JSON.stringify(imports(tree))===JSON.stringify(imports(dts))&&JSON.stringify(surface(src))===JSON.stringify(surface(out)));
  const {d,ctor,props,index}=src,env=typeGraph(tree,d,index),body=ctor.body.statements;
  need(body.length===props.length+1);
  const params=ctor.parameters.map(p=>({name:p.name.text,type:env.describe(p.type)})),fields=[];
  for(const [i,p]of props.entries()){
    const st=body[i],e=st.expression;need(ts.isExpressionStatement(st)&&ts.isBinaryExpression(e)&&e.operatorToken.kind===K.EqualsToken&&
      ts.isPropertyAccessExpression(e.left)&&e.left.expression.kind===K.ThisKeyword&&e.left.name.text===p.name.text&&ts.isIdentifier(e.right));
    const param=ctor.parameters.indexOf(binding(e.right,checker));need(param>=0&&!fields.some(f=>f.param===param));
    const type=env.describe(p.type),input=params[param].type;
    need(type.kind===input.kind&&(type.kind!=='record'||type.rust===input.rust));
    fields.push({name:p.name.text,param,type});
  }
  const end=body.at(-1);need(ts.isExpressionStatement(end)&&ts.isCallExpression(end.expression));const freeze=end.expression;
  need(!freeze.questionDotToken&&!freeze.typeArguments&&ts.isPropertyAccessExpression(freeze.expression)&&freeze.expression.name.text==='freeze'&&
    !freeze.expression.questionDotToken&&ts.isIdentifier(freeze.expression.expression)&&freeze.expression.expression.text==='Object'&&
    !binding(freeze.expression.expression,checker)&&freeze.arguments.length===1&&freeze.arguments[0].kind===K.ThisKeyword);
  const name=d.name.text,object='T_'+name,constructor='C_'+name,lines=['#![allow(non_camel_case_types,non_snake_case)]',
    'use std::rc::Rc;','#[derive(Clone)] pub struct '+constructor+'(Rc<()>);',
    'pub struct Realm('+constructor+');','impl Default for Realm { fn default()->Self { Self('+constructor+'(Rc::new(()))) } }',
    'impl Realm { pub fn load(&self)->'+constructor+' { self.0.clone() } }',
    '#[derive(Clone)] pub struct '+object+'(Rc<Fields>);','struct Fields { class: '+constructor+',',
    ...fields.map(f=>'    f_'+f.name+': '+rustType(f.type)+','),'}'];
  const propType=f=>f.type.kind==='record'&&f.type.readonly?'Readonly_'+f.name:rustType(f.type);
  for(const f of fields.filter(f=>f.type.kind==='record'&&f.type.readonly)){
    const view=propType(f);lines.push('#[derive(Clone)] pub struct '+view+'('+f.type.rust+');','impl '+view+' {',
      ...f.type.fields.map(p=>'    pub fn '+p.id+'(&self)->'+p.rust+' { self.0.'+p.id+'() }'),
      '    pub fn same_object(&self,source:&'+f.type.rust+')->bool { self.0.same_object(source) }','}');
  }
  lines.push('#[derive(Clone)] pub enum OwnProperty {',...fields.map(f=>'    P_'+f.name+'('+propType(f)+'),'),'}',
    'impl '+constructor+' {','    pub fn same_constructor(&self,other:&Self)->bool { Rc::ptr_eq(&self.0,&other.0) }',
    '    pub fn construct(&self,'+params.map(p=>'arg_'+p.name+':'+rustType(p.type)).join(',')+')->'+object+' {',
    '        '+object+'(Rc::new(Fields {class:self.clone(),'+fields.map(f=>'f_'+f.name+':arg_'+params[f.param].name).join(',')+'}))','    }',
    '    pub fn is_instance(&self,value:&dyn std::any::Any)->bool { value.downcast_ref::<'+object+'>().is_some_and(|v|self.same_constructor(&v.0.class)) }','}',
    'impl '+object+' {','    pub fn same_object(&self,other:&Self)->bool { Rc::ptr_eq(&self.0,&other.0) }',
    '    pub fn constructor(&self)->'+constructor+' { self.0.class.clone() }',
    '    pub fn is_frozen(&self)->bool { true }',
    '    pub fn own_descriptor(&self,key:&[u16])->Option<super::FrozenDescriptor<OwnProperty>> { self.get_own(key).map(super::FrozenDescriptor) }',
    '    pub fn own_keys(&self)->&\'static [&\'static [u16]] { &['+fields.map(f=>key(f.name)).join(',')+'] }',
    ...fields.map(f=>'    pub fn f_'+f.name+'(&self)->'+propType(f)+' { '+(f.type.kind==='record'&&f.type.readonly?propType(f)+'(self.0.f_'+f.name+'.clone())':'self.0.f_'+f.name+'.clone()')+' }'),
    '    pub fn get_own(&self,key:&[u16])->Option<OwnProperty> {',...fields.map(f=>'        if key=='+key(f.name)+' { return Some(OwnProperty::P_'+f.name+'(self.f_'+f.name+'())); }'),'        None','    }','}','');
  return {whole:true,rust:lines.join('\n'),frozen:{name,params,fields,inputs:env.inputs()},functions:[],constants:[]};
}

export const frozenSupport=`
pub struct FrozenDescriptor<T>(pub T);
impl<T> FrozenDescriptor<T> {
    pub fn writable(&self)->bool { false }
    pub fn enumerable(&self)->bool { true }
    pub fn configurable(&self)->bool { false }
}
// Mutable nested JSON remains owned by its originating object; freezing applies only to the outer class instance.
#[derive(Clone)]
pub enum JsonContainer {
    Array(crate::public_types::NativeArray<LiveJson>),
    Object(crate::public_types::Dictionary<LiveJson>),
}
#[derive(Clone)]
pub enum LiveJson { Null, Boolean(bool), Number(f64), String(crate::wire::WireText), Container(JsonContainer) }
`;
