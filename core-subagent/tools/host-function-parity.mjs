import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {runInNewContext} from 'node:vm';
import ts from 'typescript';
import {units} from './language.mjs';

function graph(values) {
  const objects=[],ids=new Map();
  function token(v) {
    if(v===undefined)return ['u'];
    if(v===null)return ['z'];
    if(typeof v==='boolean')return ['b',v];
    if(typeof v==='string')return ['s',units(v)];
    if(typeof v==='number'){
      const b=Buffer.alloc(8);b.writeDoubleBE(v);
      return ['n',Number.isNaN(v)?'nan':b.toString('hex')];
    }
    assert.equal(typeof v,'object','add a native/reference comparator for this value');
    if(ids.has(v))return ['@',ids.get(v)];
    const id=objects.length;ids.set(v,id);objects.push(null);
    objects[id]=Array.isArray(v)?['a',Array.from({length:v.length},(_,i)=>Object.hasOwn(v,i)?token(v[i]):null)]:
      ['o',Object.keys(v).map(k=>[units(k),token(v[k])])];
    return ['@',id];
  }
  return {roots:values.map(token),objects};
}

function literal(n){
  return n&&(ts.isStringLiteralLike(n)||ts.isNumericLiteral(n)||[ts.SyntaxKind.TrueKeyword,
    ts.SyntaxKind.FalseKeyword,ts.SyntaxKind.NullKeyword].includes(n.kind)||
    ts.isPrefixUnaryExpression(n)&&n.operator===ts.SyntaxKind.MinusToken&&ts.isNumericLiteral(n.operand));
}

function referenceFunction(source,f) {
  const st=source.statements.find(n=>ts.isFunctionDeclaration(n)&&n.name?.text===f.name&&
    n.getStart()===f.sourceRange[0]&&n.end===f.sourceRange[1]);
  assert.ok(st,'original definition missing: '+f.name);
  const declarations=[];
  for(const s of source.statements){
    if(!ts.isVariableStatement(s)||(s.declarationList.flags&ts.NodeFlags.BlockScoped)!==ts.NodeFlags.Const)continue;
    for(const d of s.declarationList.declarations)if(ts.isIdentifier(d.name)&&literal(d.initializer))
      declarations.push('const '+d.name.text+' = '+d.initializer.getText(source)+';');
  }
  const declaration='function '+st.name.text+'('+st.parameters.map(p=>p.getText(source)).join(',')+') '+st.body.getText(source);
  const js=ts.transpileModule([...declarations,declaration].join('\n'),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
  return runInNewContext(js+'\n'+st.name.text,Object.create(null),{timeout:1000});
}

// The JS oracle reads the function and its literal lexical bindings directly from
// the verified original. Neither generated Rust code nor its constants provide expectations.
export function hostFunctionReferenceCases(rows,readOriginal,samples) {
  const cases=[];
  for(const row of rows){
    const bytes=Buffer.from(readOriginal(row));
    assert.equal(createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex'),row.gitBlob);
    const source=ts.createSourceFile(row.path,bytes.toString(),ts.ScriptTarget.Latest,true);
    for(const fn of row.functions){
      const call=referenceFunction(source,fn),vectors=samples(row,fn);
      assert.ok(vectors.length,'no Windows reference vectors for '+row.path+'#'+fn.name);
      for(const [index,args]of vectors.entries()){
        assert.equal(args.length,fn.parameters.length);
        const input=graph(args),id=row.path+'#'+fn.name+' '+index;
        // Calling twice with identical input detects both fresh results and preserved references.
        let expected;
        try{expected={ok:graph([...args,call(...args),call(...args)])};}
        catch(error){
          if(error.name!=='TypeError')throw error;
          const m=/^Cannot read properties of (undefined|null) \(reading '([^']+)'\)$/.exec(error.message);
          if(!m)throw error;
          expected={nullish:[m[1]==='null',units(m[2])]};
        }
        cases.push({id,selected:row.module+'::'+fn.rustName,input,expected});
      }
    }
  }
  return cases;
}

const probeSupport=String.raw`
use std::{io::{self,Read},rc::Rc};
use serde_json::{Value as J,json};
use ported_runtime::host_function_bodies::{self as owners,Value,WireText,Dictionary,NativeArray,MaybeMissing,EvaluationError};

fn list(v:&J)->&Vec<J>{v.as_array().unwrap()}
fn units(v:&J)->Vec<u16>{list(v).iter().map(|n|u16::try_from(n.as_u64().unwrap()).unwrap()).collect()}
fn token(v:&J,nodes:&[Value])->Value{
    match v[0].as_str().unwrap(){
        "u"=>Value::Undefined,"z"=>Value::Null,"b"=>Value::Boolean(v[1].as_bool().unwrap()),
        "s"=>Value::Text(WireText(units(&v[1]))),
        "n"=>Value::Number(match v[1].as_str().unwrap(){"nan"=>f64::NAN,n=>f64::from_bits(u64::from_str_radix(n,16).unwrap())}),
        "@"=>nodes[v[1].as_u64().unwrap() as usize].clone(),tag=>panic!("unknown input tag {tag}")
    }
}
fn arguments(input:&J)->Vec<Value>{
    let table=list(&input["objects"]);
    let nodes:Vec<_>=table.iter().map(|item|{
        if item[0]=="a"{Value::Object(Rc::new(NativeArray::<Value>::new(vec![])))}
        else {assert_eq!(item[0],"o");Value::Object(Rc::new(Dictionary::<Value>::new()))}
    }).collect();
    for (id,item) in table.iter().enumerate(){
        let Value::Object(o)=&nodes[id] else {unreachable!()};
        if item[0]=="a" {
            o.downcast_ref::<NativeArray<Value>>().unwrap().replace_slots(list(&item[1]).iter().map(|x|if x.is_null(){MaybeMissing::Missing}else{
                MaybeMissing::Present(token(x,&nodes))}).collect());
        }else{
            let d=o.downcast_ref::<Dictionary<Value>>().unwrap();
            for e in list(&item[1]){d.set(WireText(units(&e[0])),token(&e[1],&nodes));}
        }
    }
    list(&input["roots"]).iter().map(|x|token(x,&nodes)).collect()
}
fn encode(v:&Value,seen:&mut Vec<Value>,table:&mut Vec<J>)->J{
    match v {
        Value::Undefined=>json!(["u"]),Value::Null=>json!(["z"]),Value::Boolean(b)=>json!(["b",b]),
        Value::Number(n)=>json!(["n",if n.is_nan(){String::from("nan")}else{format!("{:016x}",n.to_bits())}]),
        Value::Text(t)=>json!(["s",t.0]),Value::Object(o)=>{
            if let Some(i)=seen.iter().position(|other|v.same_value(other)){return json!(["@",i]);}
            let id=seen.len();seen.push(v.clone());table.push(J::Null);
            let encoded=if let Some(a)=o.downcast_ref::<NativeArray<Value>>() {
                json!(["a",a.slots().iter().map(|s|match s{MaybeMissing::Missing=>J::Null,MaybeMissing::Present(v)=>encode(v,seen,table)}).collect::<Vec<_>>()])
            } else {
                let d=o.downcast_ref::<Dictionary<Value>>().unwrap();
                json!(["o",d.readonly().keys().iter().map(|k|{
                    let MaybeMissing::Present(v)=d.get_own(&k.0)else{unreachable!()};
                    json!([k.0,encode(&v,seen,table)])
                }).collect::<Vec<_>>()])
            };
            table[id]=encoded;json!(["@",id])
        },_=>panic!("unrepresented reference vector")
    }
}
fn graph(roots:&[Value])->J{
    let (mut seen,mut table)=(vec![],vec![]);
    let result:Vec<_>=roots.iter().map(|v|encode(v,&mut seen,&mut table)).collect();
    json!({"roots":result,"objects":table})
}
fn arg_text(v:&Value)->&[u16]{if let Value::Text(s)=v{&s.0}else{panic!("text argument")}}
fn arg_number(v:&Value)->f64{if let Value::Number(n)=v{*n}else{panic!("number argument")}}
fn arg_bool(v:&Value)->bool{if let Value::Boolean(b)=v{*b}else{panic!("bool argument")}}
fn main(){
    let mut input=String::new();io::stdin().read_to_string(&mut input).unwrap();
    let cases:Vec<J>=serde_json::from_str(&input).unwrap();
    for case in cases{
        let args=arguments(&case["input"]);let id=case["selected"].as_str().unwrap();
        let result=(||{let a=call(id,&args)?;let b=call(id,&args)?;let mut roots=args.clone();roots.extend([a,b]);Ok(graph(&roots))})();
        let actual=match result{Ok(g)=>json!({"ok":g}),Err(EvaluationError::NullishProperty{null:is_null,key})=>json!({"nullish":[is_null,key.0]}),
            Err(EvaluationError::OutsideDomain)=>panic!("{} outside represented domain",case["id"])};
        assert_eq!(actual,case["expected"],"{}",case["id"]);
    }
}
`;

export function hostFunctionProbe(rows,{modulePath='ported_runtime::host_function_bodies'}={}) {
  assert.match(modulePath,/^(?:crate|ported_runtime)(?:::[A-Za-z_][A-Za-z0-9_]*)+$/);
  const cases=[];
  for(const r of rows)for(const f of r.functions){
    assert.match(r.module,/^[A-Za-z_][A-Za-z0-9_]*$/);assert.match(f.rustName,/^f_[A-Za-z_][A-Za-z0-9_]*$/);
    const args=f.parameters.map((p,i)=>{
      const v='&args['+i+']',name={'&[u16]':'arg_text',f64:'arg_number',bool:'arg_bool'}[p.rust];
      if(!name)assert.equal(p.rust,'&Value');
      return name?name+'('+v+')':v;
    });
    const call='owners::'+r.module+'::'+f.rustName+'('+args.join(',')+')';
    const wrapper={'WireText':'Value::Text','bool':'Value::Boolean','f64':'Value::Number'}[f.rustResult];
    if(!wrapper)assert.equal(f.rustResult,'Value');
    cases.push('        "'+r.module+'::'+f.rustName+'" => '+call+(wrapper?'.map('+wrapper+')':'')+',');
  }
  return probeSupport.replace('ported_runtime::host_function_bodies',modulePath)+'\nfn call(id:&str,args:&[Value])->Result<Value,EvaluationError>{\n    match id {\n'+cases.join('\n')+
    '\n        _=>panic!("unknown generated function {id}"),\n    }\n}\n';
}
