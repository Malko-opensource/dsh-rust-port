import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {mkdtempSync,writeFileSync,rmSync,mkdirSync,readFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import path,{join} from 'node:path';
import ts from 'typescript';
import {root} from './convert.mjs';
import {units} from './language.mjs';
import {independentPathCensus,replayPathStage} from './native-path-expressions-proof.mjs';

const K=ts.SyntaxKind;
const tag=x=>typeof x==='boolean'?x:units(x);
const samples=['','a','/','//','///','//leaf','/../a.','dir/.','a/./..','name.ext/','a//b/','a/b//c','C:','Z:leaf','x:/f','q:../.x','C:\\foo\\bar..','\\\\HOST\\share','\\\\HOST///share/','\\\\?\\C:\\x','//server/','\\first/second\\leaf.foo','a/\ud800.\udfff','\0.X','...','💡.txt'];
export function pathCases(rows,read){
  const cases=[];
  for(const row of rows){
    const file=ts.createSourceFile(row.path,read(row.source).toString(),99,true),expressions=new Map();
    function walk(n){if(ts.isExpression(n))expressions.set(n.getStart(file)+':'+n.end,n);ts.forEachChild(n,walk);}walk(file);
    const calls=new Map(row.calls.map(c=>[c.range.join(':'),c]));
    for(const site of row.sites){
      const capture=new Map(site.operands.map((a,i)=>[a.range.join(':'),i])),expr=expressions.get(site.range.join(':'));assert.ok(expr);
      for(const os of ['posix','win32']){
        const id=row.module+'::'+site.id;
        for(let sample=0;sample<samples.length+capture.size;sample++){
          const inputs=site.operands.map((_,i)=>samples[(sample+5*i)%samples.length]);
          const fail=sample<samples.length?-1:sample-samples.length,log=[],failure={};
          function evaluate(n){
            const k=n.getStart(file)+':'+n.end;
            if(capture.has(k)){const i=capture.get(k);log.push(i);if(i===fail)throw failure;return inputs[i];}
            if(ts.isParenthesizedExpression(n)||ts.isAsExpression(n)||ts.isSatisfiesExpression(n)||ts.isNonNullExpression(n)||ts.isTypeAssertionExpression(n))return evaluate(n.expression);
            if(ts.isStringLiteralLike(n))return n.text;
            if(ts.isCallExpression(n)){const d=calls.get(k);assert.ok(d);const platform=d.spec==='node:path'?os:d.spec.slice('node:path/'.length);return path[platform][d.name](...n.arguments.map(evaluate));}
            if(ts.isPrefixUnaryExpression(n)&&n.operator===K.ExclamationToken)return !evaluate(n.operand);
            assert.ok(ts.isBinaryExpression(n));switch(n.operatorToken.kind){
              case K.AmpersandAmpersandToken:return evaluate(n.left)&&evaluate(n.right);
              case K.BarBarToken:return evaluate(n.left)||evaluate(n.right);
              case K.EqualsEqualsEqualsToken:return evaluate(n.left)===evaluate(n.right);
              case K.ExclamationEqualsEqualsToken:return evaluate(n.left)!==evaluate(n.right);
              default:throw Error('Unsupported comparison expression');
            }
          }
          let expected;try{expected=tag(evaluate(expr));}catch(err){assert.equal(err,failure);expected=null;}
          cases.push({id,site:site.range[0],os,inputs:inputs.map(units),fail,log,expected});
        }
      }
    }
  }
  return cases;
}
export function nativeBuiltinCases({joinExpressions=true}={}){
  const cases=[];
  for(const os of ['posix','win32'])for(const name of ['dirname','basename','extname','isAbsolute'])for(const arg of samples){
    const endings=name==='basename'?[undefined,'','.',arg,'.x','leaf','/','\\','.txt','ame.ext','longer/name.ext','\udfff']: [undefined];
    for(const ending of endings)cases.push({builtin:name,os,path:units(arg),suffix:ending===undefined?null:units(ending),expected:tag(path[os][name](arg,...(ending===undefined?[]:[ending])))});
  }
  if(joinExpressions)for(const os of ['posix','win32']){
    const inputs=[[],['C:','relative'],['','//server/share','child'],['C:/one','../two','./'],
      ['\\\\HOST\\share','..','leaf'],['\\\\?\\C:\\','child'],['C:','CON:','child']];
    for(const [i,part] of samples.entries())inputs.push([part],[part,samples[(i+9)%samples.length],'.']);
    for(const parts of inputs){
      cases.push({builtin:'join',os,parts:parts.map(units),expected:tag(path[os].join(...parts))});
    }
  }
  return cases;
}
export function pathProbe(rows,stage,{joinExpressions=true}={}){
  const include=p=>JSON.stringify(join(stage,p).replaceAll('\\','/')),arms=[];
  for(const r of rows)for(const f of r.functions){
    assert.match(r.module,/^port_\w+$/);assert.match(f.id,/^expr_[0-9a-f]+$/);
    const args=['flavor',...Array.from({length:f.arity},(_,i)=>'|| value('+i+')')];
    arms.push(JSON.stringify(r.module+'::'+f.id)+' => native_path_expressions::'+r.module+'::'+f.id+'::<usize>('+args.join(', ')+').ok().map(|v|json!('+(f.result==='boolean'?'v':'v.0')+')).unwrap_or(Value::Null)');
  }
  const modules=stage
    ? '#[path='+include('runtime/src/native_path_ops.rs')+'] pub mod native_path_ops;\n#[path='+include('runtime/src/native_path_expressions/mod.rs')+'] pub mod native_path_expressions;'
    : 'use ported_runtime::{native_path_ops,native_path_expressions};';
  const joinModule=stage&&joinExpressions?'#[path='+include('runtime/src/node_path/mod.rs')+'] mod node_path;':'';
  const joinCase=joinExpressions?'"join"=>{let parts=row["parts"].as_array().unwrap().iter().map(text).collect::<Vec<_>>();json!(flavor.join(&parts.iter().map(|part|part.0.as_slice()).collect::<Vec<_>>()))},':'';

  return `pub use ported_runtime::wire;use wire::WireText;use serde_json::{json,Value};use std::{cell::RefCell,io::{self,Read}};
${modules}
${joinModule}
use native_path_ops::{Flavor,dirname,basename,extname,is_absolute};fn text(v:&Value)->WireText{WireText(v.as_array().unwrap().iter().map(|x|u16::try_from(x.as_u64().unwrap()).unwrap()).collect())}
fn main(){let mut input=String::new();io::stdin().read_to_string(&mut input).unwrap();for row in &serde_json::from_str::<Vec<Value>>(&input).unwrap(){let flavor=if row["os"]=="posix"{Flavor::Posix}else{Flavor::Windows};
if let Some(op)=row["builtin"].as_str(){let p=row["path"].as_array().map(|_|text(&row["path"])).unwrap_or_else(||WireText(Vec::new()));let got=match op{${joinCase}"dirname"=>json!(dirname(flavor,&p).0),"basename"=>{let suffix=row["suffix"].as_array().map(|_|text(&row["suffix"]));json!(basename(flavor,&p,suffix.as_ref()).0)},"extname"=>json!(extname(flavor,&p).0),"isAbsolute"=>json!(is_absolute(flavor,&p)),_=>panic!()};assert_eq!(got,row["expected"],"{row}");continue;}
let log=RefCell::new(Vec::new());let value=|i:usize|{log.borrow_mut().push(i);if row["fail"].as_i64()==Some(i as i64){Err(i)}else{Ok(text(&row["inputs"][i]))}};
let got=match row["id"].as_str().unwrap(){${arms.join(',\n')},_=>panic!("unknown expression")};assert_eq!(got,row["expected"],"{row}");assert_eq!(json!(*log.borrow()),row["log"],"{row}");}}
`;
}
export async function comparePathStage(stage){
  if(process.platform!=='win32')throw Error('The native differential comparison is reserved for Windows');
  const {manifest,read}=replayPathStage(stage);independentPathCensus(manifest.rows,read);
  const joinExpressions=!!manifest.nodePathHashes;
  const cases=pathCases(manifest.rows,read),builtins=nativeBuiltinCases({joinExpressions}),folder=mkdtempSync(join(tmpdir(),'native-path-comparison-'));
  try{
    mkdirSync(join(folder,'src'));writeFileSync(join(folder,'src/main.rs'),pathProbe(manifest.rows,stage,{joinExpressions}));
    const runtime=join(root,'runtime');writeFileSync(join(folder,'Cargo.toml'),'[package]\nname="native-path-comparison"\nversion="0.0.0"\nedition="2021"\n[dependencies]\nserde_json="1"\nported-runtime={path='+JSON.stringify(runtime.replaceAll('\\','/'))+'}\n');
    const run=spawnSync('cargo',['run','--offline','--quiet'],{cwd:folder,input:JSON.stringify([...cases,...builtins]),encoding:'utf8',timeout:660000,
      maxBuffer:8*1024*1024,env:{...process.env,CARGO_TARGET_DIR:process.env.CARGO_TARGET_DIR??join(runtime,'target')}});
    assert.equal(run.status,0,run.error?.message??run.stderr);return {expressions:cases.length,builtins:builtins.length};
  }finally{rmSync(folder,{recursive:true,force:true});}
}
