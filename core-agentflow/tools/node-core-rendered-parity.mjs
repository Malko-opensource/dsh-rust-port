import {units} from './language.mjs';

const text=['', '"\\\n', '\0\b\t\r\f\u001f','<item>','\ud800','\udfff','a\ud800b','한글😀','\u2028\u2029'];
const numbers=[0,-0,1,-7.5,NaN,Infinity,-Infinity,1e-7,1e21];
export function renderedCases(params){
  return Array.from({length:18},(_,i)=>params.map((p,j)=>{
    const k=i+j;
    if(p.type==='number')return numbers[k%numbers.length];
    if(p.type==='string')return text[k%text.length];
    if(p.type==='optional-string')return i%2?text[Math.floor(i/2)%text.length]:undefined;
    return Object.fromEntries(p.fields.map((f,h)=>[f.name,f.domain==='number'?numbers[(k+h)%numbers.length]:text[(k+h)%text.length]]));
  }));
}
export function renderedExpected(fn,args){
  const a=fn(...args),b=fn(...args);
  if(!Array.isArray(a)||a===b||a.some((o,i)=>o===b[i]))throw Error('Original rendered allocation differs');
  return a.map(o=>Object.entries(o).map(([k,v])=>{if(typeof v!=='string')throw Error('Original record field is not text');return [units(k),units(v)];}));
}
const vector=s=>'vec!['+units(s).join(',')+']';
const num=n=>{const b=Buffer.alloc(8);b.writeDoubleBE(n);return 'f64::from_bits(0x'+b.toString('hex')+')';};
export function renderedProbe(rows){
  const defs=[],calls=new Map(),render=rows.filter(r=>r.rendered);
  if(!render.length)return {defs,calls};
  defs.push('use ported_runtime::public_types::{NativeArray,Unknown,Dictionary,MaybeMissing};','use ported_runtime::wire::WireText;',
    'fn contents(a: &NativeArray<Unknown>, b: &NativeArray<Unknown>) -> Value {',
    '    assert!(!a.same_array(b)); let mut records = Vec::new();',
    '    for (i, slot) in a.slots().into_iter().enumerate() {',
    '        let (MaybeMissing::Present(Unknown::Object(o)), MaybeMissing::Present(Unknown::Object(other))) = (slot, b.slot(i)) else { panic!("record") };',
    '        assert!(!std::rc::Rc::ptr_eq(&o, &other)); let d=o.downcast_ref::<Dictionary<Unknown>>().unwrap();',
    '        let fields: Vec<_> = d.readonly().keys().into_iter().map(|k| {',
    '            let MaybeMissing::Present(Unknown::Text(v))=d.get_own(&k.0) else { panic!("text") }; (k.0,v.0)',
    '        }).collect(); records.push(fields);','    }','    json!(records)','}');
  for(const r of render){
    const fn=r.functions[0],owner='ported_runtime::node_core_modules::'+r.module+'::',args=fn.params;
    const typename=i=>'Input_'+r.module+'_'+i;
    for(const [i,p]of args.entries())if(p.type==='render-record'){
      const ty=f=>f.domain==='string'?'WireText':'f64';
      defs.push('#[allow(non_camel_case_types, non_snake_case)]','struct '+typename(i)+' { '+p.fields.map(f=>f.id+':'+ty(f)).join(', ')+' }','impl '+owner+'Fields'+i+' for '+typename(i)+' {',
        ...p.fields.map(f=>'    fn '+f.id+'(&self) -> '+ty(f)+' { self.'+f.id+(f.domain==='string'?'.clone()':'')+' }'),'}');
    }
    calls.set(r.path,renderedCases(args).map((row,caseIndex)=>{
      const actual=row.map((v,i)=>{
        const p=args[i];
        if(p.type==='render-record')return '&'+typename(i)+' { '+p.fields.map(f=>f.id+':'+(f.domain==='number'?num(v[f.name]):'WireText('+vector(v[f.name])+')')).join(', ')+' }';
        if(p.type==='number')return num(v);
        if(p.type==='optional-string')return v===undefined?'None':'Some(&'+vector(v)+')';
        return '&'+vector(v);
      });
      const matching=r.consumers.filter(site=>site.arity===args.length||row.slice(site.arity).every(v=>v===undefined));
      const site=matching[Math.floor(caseIndex/2)%matching.length];
      const call=site?owner+site.rust+'('+actual.slice(0,site.arity).join(', ')+')':owner+'f_'+fn.name+'('+actual.join(', ')+')';
      return 'contents(&'+call+', &'+call+')';
    }));
  }
  return {defs,calls};
}
