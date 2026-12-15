import ts from 'typescript';
import {createHash} from 'node:crypto';
import {contracts} from './contracts.mjs';
import {units} from './language.mjs';

const K=ts.SyntaxKind;
export const miss=Symbol('unrepresented Host type or expression');
export function requireShape(condition){if(!condition)throw miss;return condition;}
export const identifier=s=>typeof s==='string'&&/^[A-Za-z_][A-Za-z0-9_]*$/.test(s);
export const key=(path,name)=>path+'\0'+name;
export const blob=raw=>{const b=Buffer.from(raw);return createHash('sha1').update('blob '+b.length+'\0').update(b).digest('hex');};
export const text=s=>'crate::wire::WireText(vec!['+units(s).join(',')+'])';
export const base={
  string:{kind:'string',rust:'crate::wire::WireText'}, number:{kind:'number',rust:'f64'},boolean:{kind:'boolean',rust:'bool'},
  undefined:{kind:'undefined',rust:'crate::public_types::Undefined'}, null:{kind:'null',rust:'crate::public_types::Null'},
  void:{kind:'void',rust:'()'},unknown:{kind:'unknown',rust:'crate::public_types::Unknown'},
};
export const wrapper=(kind,inner)=>({kind,inner,rust:({optional:'crate::public_types::MaybeUndefined',nullable:'Option',
  array:'crate::public_types::NativeArray',readonlyArray:'crate::public_types::ReadonlyArray'})[kind]+'<'+inner.rust+'>'});
export function propSymbol(c,n){
  const s=c.getSymbolAtLocation(n);
  return s?.flags&ts.SymbolFlags.Alias?c.getAliasedSymbol(s):s;
}
function variants(decl){return new Map(decl.values.map((s,i)=>[s,i]));}

export function hostTypes(sources,registries,checker,packages=new Map()){
  const names=new Map(),rusts=new Map(),lib=/[\\/]typescript[\\/]lib[\\/]lib\.[\w.-]+\.d\.ts$/;
  const digests=new Map();
  function checked(row){
    if(!sources.has(row.path))return false;
    if(!digests.has(row.path))digests.set(row.path,blob(sources.get(row.path)));
    if(row.gitBlob!==digests.get(row.path)||!identifier(row.module))throw Error('Stale native Host owner '+row.path);
    return true;
  }
  function add(row,n,t){if(!identifier(n))throw Error('Invalid published type '+n);names.set(key(row.path,n),{...t,origin:row.path,name:n});}
  for(const r of registries.nativeContracts??[])if(checked(r)){
    const parsed=contracts(r.path,sources.get(r.path).toString());
    for(const d of parsed?.items??[])if(r.types.includes(d.name)){
      const v=variants(d);if(new Set(v.values()).size!==v.size)continue;
      add(r,d.name,{kind:'enum',rust:'crate::contracts::'+r.module+'::T_'+d.name,variants:v});
    }
  }
  for(const r of registries.branded??[])if(checked(r))for(const t of r.types)
    add(r,t.name,{kind:'brand',rust:'crate::brands::'+r.module+'::T_'+t.name,primitive:t.primitive.toLowerCase()});
  for(const r of registries.publicTypeModules??[])if(checked(r))for(const t of r.types){
    const old=names.get(key(r.path,t.name)),rust=t.rust;
    if(!rust?.startsWith('crate::')||!t.publicDeclaration)continue;
    const native=t.targetRust?.replaceAll('super::','crate::public_types::');
    if(old?.kind==='enum')continue;
    const primitive=Object.values(base).find(v=>v.rust===native);
    add(r,t.name,{kind:primitive?.kind??(t.nominal?'brand':t.fields?'record':'named'),rust,native,
      ...(t.nominal&&{primitive:t.nominal.primitive.toLowerCase()}),...(t.fields&&{fields:t.fields})});
  }
  for(const t of names.values()){rusts.set(t.rust,t);if(t.native&&!rusts.has(t.native))rusts.set(t.native,t);}
  for(const t of Object.values(base))rusts.set(t.rust,t);
  function resolve(n,c=checker){
    requireShape(n);
    if(ts.isParenthesizedTypeNode(n))return resolve(n.type,c);
    if(ts.isUnionTypeNode(n)){
      const absent=n.types.filter(t=>t.kind===K.UndefinedKeyword);
      const nulls=n.types.filter(t=>ts.isLiteralTypeNode(t)&&t.literal.kind===K.NullKeyword);
      const rest=n.types.filter(t=>!absent.includes(t)&&!nulls.includes(t));
      requireShape(rest.length===1&&(absent.length||nulls.length));
      let inner=resolve(rest[0],c);if(nulls.length)inner=wrapper('nullable',inner);return absent.length?wrapper('optional',inner):inner;
    }
    if(ts.isArrayTypeNode(n))return wrapper('array',resolve(n.elementType,c));
    if(ts.isTypeOperatorNode(n)&&n.operator===K.ReadonlyKeyword&&ts.isArrayTypeNode(n.type))return wrapper('readonlyArray',resolve(n.type.elementType,c));
    if(ts.isLiteralTypeNode(n)&&n.literal.kind===K.NullKeyword)return base.null;
    const scalar=({[K.StringKeyword]:'string',[K.NumberKeyword]:'number',[K.BooleanKeyword]:'boolean',[K.UnknownKeyword]:'unknown',
      [K.UndefinedKeyword]:'undefined',[K.VoidKeyword]:'void'})[n.kind];if(scalar)return base[scalar];
    requireShape(ts.isTypeReferenceNode(n));
    const s=propSymbol(c,n.typeName),ds=s?.declarations;
    requireShape(ds?.length);
    if(n.typeArguments?.length===1&&ds.every(d=>lib.test(d.getSourceFile().fileName))&&['ReadonlyArray','Array'].includes(s.name))
      return wrapper(s.name==='Array'?'array':'readonlyArray',resolve(n.typeArguments[0],c));
    requireShape(!n.typeArguments&&ds.every(d=>d.getSourceFile()===ds[0].getSourceFile()));
    const path=ds[0].getSourceFile().fileName.replace(/^\/pinned-port\//,'');
    const t=requireShape(names.get(key(path,s.name))), inputs=new Set(),seen=new Set();
    let alias=c.getSymbolAtLocation(n.typeName);
    while(alias?.flags&ts.SymbolFlags.Alias&&!seen.has(alias)){
      seen.add(alias);
      for(const decl of alias.declarations??[]){
        let x=decl;while(x&&!ts.isImportDeclaration(x)&&!ts.isExportDeclaration(x))x=x.parent;
        const spec=x?.moduleSpecifier?.text;if(!spec||spec.startsWith('.'))continue;
        const pkg=packages.get(spec.startsWith('@')?spec.split('/').slice(0,2).join('/'):spec.split('/')[0]);
        if(pkg)inputs.add(pkg.root+'/package.json');
      }
      alias=c.getImmediateAliasedSymbol(alias);
    }
    return {...t,inputs:[...inputs]};
  }
  function field(t,name){
    const f=requireShape(t.fields?.find(p=>p.name===name));requireShape(!f.optional&&identifier(f.id));
    return {id:f.id,type:requireShape(rusts.get(f.rust.replaceAll('super::','crate::public_types::')))};
  }
  return {resolve,field,names,checked};
}
