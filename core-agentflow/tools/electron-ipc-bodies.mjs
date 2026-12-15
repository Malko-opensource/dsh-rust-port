import ts from 'typescript';
import {createHash} from 'node:crypto';
import {existingLocalCommand} from './electron-preload-carriers.mjs';
import {rustOracleTest} from './electron-ipc-body-vectors.mjs';
import {ipcOwnerGuard} from './electron-ipc-types.mjs';
import {channelResolver,electronReceiver} from './electron-preload.mjs';
import {preloadChecker} from './electron-forwarding-shape.mjs';
import {lowerPayloadGuard,lowerNumericNormalization} from './electron-ipc-body-expressions.mjs';

export const electronIpcBodiesTarget='desktop/src/electron_ipc_bodies.rs';

const prelude=`// Generated from payload-only expressions of fixed Electron IPC handlers.
// Each function applies at its original statement, after the existing owner's
// checks. A generated fragment does not implement or authorize its command.
#![allow(dead_code)]
use serde_json::Value;

fn js_type(arg: Option<&Value>) -> &'static str {
    match arg {
        None => "undefined",
        Some(Value::Null | Value::Array(_) | Value::Object(_)) => "object",
        Some(Value::Bool(_)) => "boolean",
        Some(Value::Number(_)) => "number",
        Some(Value::String(_)) => "string",
    }
}`;

// Fixed pairs are supplied by the whole-tree, scope-bound IPC scan. Never use
// line ranges, per-channel snippets, or the spelling of an IPC parameter alone.
export function electronIpcBodies(sources,{pairs,readPort}) {
  const knownOwner='b220495fdedf0e1a16de68b2eb5ecbcaa10c0facd149e67869961f2b81f8127f';
  let native='';
  if(readPort){
    try {
      const src=readPort('desktop/src/welcome_window.rs').toString().replace(/\r\n/g,'\n');
      if(createHash('sha256').update(src).digest('hex')==='5ef95f979589900c338a623f310aa0be6f9510fedf1b3185533e2b729854033f'&&
        existingLocalCommand(p=>readPort(p).toString(),{webview:'welcome-*',capability:'native-welcome',module:'welcome_window'},'welcome_action')) native=src;
    }catch(e){if(e.code!=='ENOENT')throw e;}
  }
  const byPath=new Map(),trees=new Map(),bodies=[],diagnostics=[],emitted=[];
  for(const pair of pairs){
    if(pair.handlers.length!==1)continue;
    const [handler]=pair.handlers;
    const sites=byPath.get(handler.path)??new Map();
    sites.set(handler.start,{channel:pair.channel,guard:handler.ownerGuard?.sha256});
    byPath.set(handler.path,sites);
  }
  for(const path of byPath.keys()){
    const source=sources.get(path);
    if(!source)throw Error('Missing IPC handler source '+path);
    trees.set(path,ts.createSourceFile(path,source.toString(),ts.ScriptTarget.Latest,true));
  }
  const checker=preloadChecker(trees),resolve=channelResolver(sources,checker),names=new Set();
  for(const [path,tree] of trees){
    const sites=byPath.get(path),seen=new Set();
    function visit(n){
      if(ts.isCallExpression(n)&&sites.has(n.getStart())){
        const start=n.getStart(),{channel,guard}=sites.get(start),fn=n.arguments[1];
        const m=n.expression;
        const method=ts.isPropertyAccessExpression(m)?m.name.text:
          ts.isElementAccessExpression(m)&&ts.isStringLiteralLike(m.argumentExpression)?m.argumentExpression.text:undefined;
        if(method!=='handle'||!electronReceiver(m.expression,checker,'ipcMain')||!n.arguments[0]||resolve(n.arguments[0])!==channel)throw Error('IPC handler identity changed '+path);
        seen.add(start);
        if(fn&&(ts.isArrowFunction(fn)||ts.isFunctionExpression(fn))&&ts.isBlock(fn.body)){
          const originalOwner=ipcOwnerGuard(fn,checker)?.sha256;
          function record(item,st,index){
            if(!item)return;
            const site={path,channel,handlerStart:start,start:st.getStart(),end:st.end,line:tree.getLineAndCharacterOfPosition(st.getStart()).line+1};
            if(item.reason){diagnostics.push({...site,statement:index,reason:item.reason});return;}
            if(names.has(item.function))throw Error('Ambiguous IPC Rust identifier '+item.function);
            names.add(item.function);
            const {code,...data}=item;
            const mounted=guard===knownOwner&&originalOwner===guard&&index===1&&native.includes('guard::'+data.function+'(');
            bodies.push({...site,...data,status:mounted?'mounted-fragment':'generated-fragment',...(mounted&&{target:'desktop/src/welcome_window.rs'})});
            emitted.push(code);
          }
          fn.body.statements.forEach((st,i)=>record(lowerPayloadGuard(st,fn,checker,channel,i),st,i));
          let index=0;
          function normalization(node){
            if(ts.isCallExpression(node)){
              const rule=lowerNumericNormalization(node,fn,checker,channel,index);
              if(rule){record(rule,node,index);index++;}
            }
            ts.forEachChild(node,normalization);
          }
          normalization(fn.body);
        }else diagnostics.push({path,channel,handlerStart:start,reason:'non-block-handler'});
      }
      ts.forEachChild(n,visit);
    }
    visit(tree);
    if(seen.size!==sites.size)throw Error('Unmatched IPC handler offset in '+path);
  }
  const helpers=[];
  if(emitted.some(code=>code.includes('js_round(')))helpers.push(`fn js_round(value: f64) -> f64 {
    if !value.is_finite() || value == 0.0 { return value; }
    if (-0.5..0.0).contains(&value) { return -0.0; }
    let lower = value.floor();
    if value - lower < 0.5 { lower } else { lower + 1.0 }
}`);
  return {rust:[prelude,...helpers,...emitted,rustOracleTest(bodies),''].join('\n\n'),bodies,diagnostics};
}
