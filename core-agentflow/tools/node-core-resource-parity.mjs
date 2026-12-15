import ts from 'typescript';
import {Script} from 'node:vm';
import {fileURLToPath} from 'node:url';
import {rustString} from './contracts.mjs';
import {units} from './language.mjs';
import {preloadChecker} from './electron-forwarding-shape.mjs';
import {compileResourceModule} from './node-core-resources.mjs';

const locations = [
  'file:///C:/Program%20Files/DSH/node_modules/pkg/lib/index.js',
  'file:///d:/%E9%9F%93%F0%9F%92%99/%25%23%3F/lib/index.js?module=2#fragment',
  'file://server/share/pkg/lib/index.js', 'file://xn--bcher-kva.test/share/pkg/lib/index.js',
  'file://127.0.0.1/share/pkg/lib/index.js','file://[::1]/share/pkg/lib/index.js',
  'file:///C:/path%2Fname/lib/module.js','file:///C:/path%5Cname/lib/module.js',
  'file:///C:/bad%FF/lib/module.js','file:///C:/broken%/lib/module.js','file:///no-drive/lib/module.js',
  'https://example.invalid/pkg/lib/module.js','data:text/plain,example',
];
function snapshot(value){
  if (value===null||typeof value==='boolean')return value;
  if (typeof value==='string')return {text:units(value)};
  if (typeof value==='number'){const b=Buffer.alloc(8);b.writeDoubleBE(value);return {number:Number.isNaN(value)?'nan':b.toString('hex')};}
  if (Array.isArray(value))return {array:Array.from(value,snapshot)};
  return {object:Object.keys(value).map(k=>[units(k),snapshot(value[k])])};
}
export function resourceReference(row,source){
  const file=ts.createSourceFile(row.path,source,ts.ScriptTarget.Latest,true);
  const dts=row.resourceDeclaration;
  const compiled=compileResourceModule(file,preloadChecker(new Map([[row.path,file]])),dts);
  if(!compiled||JSON.stringify(compiled.resources)!==JSON.stringify(row.resources))throw Error('Changed resource export ABI '+row.path);
  return locations.map((location,i)=>{
    // Substitute only the ESM loader's import.meta.url binding, then execute the original module body.
    const transform=ctx=>tree=>{
      const visit=node=>ts.isPropertyAccessExpression(node)&&ts.isMetaProperty(node.expression)&&
        node.expression.keywordToken===ts.SyntaxKind.ImportKeyword&&node.name.text==='url'
        ?ctx.factory.createStringLiteral(location):ts.visitEachChild(node,visit,ctx);
      return ts.visitNode(tree,visit);
    };
    const js=ts.transpileModule(source,{compilerOptions:{target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.CommonJS},
      transformers:{before:[transform]}}).outputText;
    const sandbox={exports:{},URL,require:spec=>{
      if(spec!=='node:url')throw Error('Unexpected resource module dependency '+spec);
      return {fileURLToPath:value=>fileURLToPath(value,{windows:true})};
    }};
    let value;
    try{new Script(js,{filename:row.path}).runInNewContext(sandbox,{timeout:1000});
      value=row.consumers.map(s=>snapshot(sandbox.exports[s.export]));
    }catch(e){
      if(!['ERR_INVALID_URL','ERR_INVALID_URL_SCHEME','ERR_INVALID_FILE_URL_PATH'].includes(e.code)&&e.name!=='URIError')throw e;
      value={name:e.name,code:e.code??null,message:e.message,input:e.input?.toString()??null,base:e.base??null};
    }
    return [row.path,'module-url',i,value];
  });
}
export function resourceProbe(rows){
  const defs=[],calls=new Map();
  if(!rows.some(r=>r.resources))return {defs,calls};
  defs.push(`fn resource_snapshot(v: &ported_runtime::data_values::Value) -> Value {
    use ported_runtime::data_values::Value as Js;
    match v {
        Js::Null => Value::Null, Js::Bool(b) => json!(b), Js::Text(s) => json!({"text":s}),
        Js::Number(x) => json!({"number": if x.is_nan() { "nan".into() } else { format!("{:016x}", x.to_bits()) }}),
        Js::Array(a) => json!({"array":a.borrow().iter().map(resource_snapshot).collect::<Vec<_>>() }),
        Js::Object(o) => { let o=o.borrow(); json!({"object":o.own_keys().into_iter().map(|k|json!([k,resource_snapshot(o.get(k).unwrap())])).collect::<Vec<_>>()}) }
    }
}`);
  for (const row of rows.filter(r=>r.resources)){
    if(!/^[A-Za-z_][A-Za-z0-9_]*$/.test(row.module))throw Error('Invalid resource module');
    const owner='ported_runtime::node_core_modules::'+row.module+'::';
    const reads=row.consumers.map(s=>{
      if(!/^read_\d+_\d+$/.test(s.symbol))throw Error('Invalid resource read');
      const read=owner+s.symbol+'(&module)';
      return row.resources.find(v=>v.name===s.export)?.kind==='path'?'json!({"text":'+read+'})':'resource_snapshot(&'+read+')';
    });
    const checks=row.consumers.filter(s=>row.resources.find(v=>v.name===s.export).kind==='literal').map(s=>{
      const read=owner+s.symbol;
      return `match (${read}(&module),${read}(&same),${read}(&fresh)) {
        (Js::Object(a),Js::Object(b),Js::Object(c)) => assert!(Rc::ptr_eq(&a,&b) && !Rc::ptr_eq(&a,&c)),
        (Js::Array(a),Js::Array(b),Js::Array(c)) => assert!(Rc::ptr_eq(&a,&b) && !Rc::ptr_eq(&a,&c)), _=>panic!("literal identity")
      };`;
    });
    calls.set(row.path,['{ use std::rc::Rc; use ported_runtime::data_values::Value as Js; let mut realm='+owner+'Realm::default();',
      'for (i,location) in ['+locations.map(rustString).join(',')+'].into_iter().enumerate() {',
      'let url=url::Url::parse(location).unwrap(); let observed=match realm.load(&url) {',
      'Ok(module)=>{ let same=realm.load(&url).unwrap(); let fresh='+owner+'Realm::default().load(&url).unwrap();',
      'assert!(Rc::ptr_eq(&module,&same) && !Rc::ptr_eq(&module,&fresh));',...checks,'json!(['+reads.join(',')+']) },',
      'Err(e)=>{ assert!(Rc::ptr_eq(&e,&realm.load(&url).err().unwrap())); json!({"name":e.name,"code":e.code,"message":e.message,"input":e.input,"base":e.base}) } };',
      'rows.push(json!(['+rustString(row.path)+',"module-url",i,observed])); }}']);
  }
  return {defs,calls};
}
