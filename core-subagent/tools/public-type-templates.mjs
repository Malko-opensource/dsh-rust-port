import ts from 'typescript';
import {proof,plain} from './public-type-graph.mjs';

const K=ts.SyntaxKind;
export function openParameters(node){
  const env=new Map(),parameters=[];
  for(const p of node.typeParameters){
    const name=p.name.text;proof(plain(name)&&!env.has(name)&&!p.modifiers&&!p.default&&(!p.constraint||p.constraint.kind===K.StringKeyword));
    const rust='P_'+parameters.length,bound=p.constraint?'string':'any';
    parameters.push({name,rust,bound});env.set(name,{rust,shape:p.constraint?'scalar':'parameter',stringType:!!p.constraint});
  }
  return {parameters,env};
}
export function parametersIn(ctx,strings){
  const p=ctx.parameters??[];
  const used=p.filter(t=>strings.some(s=>s&&new RegExp('\\b'+t.rust+'\\b').test(s)));
  const application=used.length?'<'+used.map(p=>p.rust).join(', ')+'>':'';
  const definition=used.length?'<'+used.map(p=>p.rust+': '+(p.bound==='string'?'super::StringValue':'Clone')).join(', ')+'>':'';
  return {application,definition,used};
}
export function applyTemplate(open,env){
  const params=open.parameters;proof(params?.length===env.size);
  const args=params.map(p=>env.get(p.name));
  const replace=s=>s?.replace(/\bP_(\d+)\b/g,(whole,i)=>{proof(args[i]);return args[i].rust;});
  const fields=open.fields?.map(f=>{
    const bare=f.optional?f.rust.slice('super::MaybeMissing<'.length,-1):f.rust;
    const index=params.findIndex(p=>p.rust===bare),value=args[index];
    return {...f,rust:replace(f.rust),frozen:replace(f.frozen),...(value?{domain:value.domain,shape:value.shape,stringAccess:value.stringAccess}:{})};
  });
  return {rust:open.rust+'<'+args.map(a=>a.rust).join(', ')+'>',shape:open.shape,fields,frozen:replace(open.frozen)};
}
export function stringSupport(enums,domains,brand){
  const lines=['mod string_only {pub trait Sealed{}}','pub trait StringValue: string_only::Sealed + Clone {}',
    'impl<T:string_only::Sealed+Clone> StringValue for T{}','impl string_only::Sealed for crate::wire::WireText{}'];
  if(brand)lines.push('impl<B> string_only::Sealed for crate::brand::BrandedString<B>{}');
  for(const t of [...new Set([...enums,...domains])].sort())lines.push('impl string_only::Sealed for '+t+'{}');
  return lines.join('\n')+'\n';
}
