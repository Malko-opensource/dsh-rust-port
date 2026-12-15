import ts from 'typescript';
import {createHash} from 'node:crypto';
import {rustString} from './contracts.mjs';
import {local} from './raster-policy.mjs';
export const requestPath=local+'request-image.ts';
const indexPath=local+'index.ts';
export const limiterPath=local+'compression-limiter.ts';
const printer=ts.createPrinter({removeComments:true,newLine:ts.NewLineKind.LineFeed});
const proof='96c15d6cf934d524b988f9b58b071f77e0de250c7122d41dbc540b5a22ea1aa5';
function parse(path,sources){
  const t=ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true);
  if(t.parseDiagnostics.length)throw Error('Invalid request source '+path);
  return t;
}
// JSON.stringify visits plain object keys in source order. Encode the same
// lexical JSON on Rust without routing UTF-16 through a lossy UTF-8 String.
function descriptor(expression,t){
  const fragments=[],ops=[];
  const flush=()=>{if(fragments.length)ops.push('out.push_str('+rustString(fragments.splice(0).join(''))+');');};
  const inputs={
    'REQUEST_IMAGE_TRANSFORM_VERSION':'serde_json::to_string(TRANSFORM_VERSION).unwrap()',
    'attachment.attachmentId':'crate::js_text::to_json(&attachment.f_attachmentId.value().0).unwrap().get().to_owned()',
    'target.width':'number(target.f_width.get())','target.height':'number(target.f_height.get())',
    'target.maxImageBytes':'number(target.f_maxImageBytes.get())','target.imageTargetBytes':'number(target.f_imageTargetBytes.get())',
    'policy.minShrinkFactor':'number(policy.min_shrink_factor)','policy.byteHeadroom':'number(policy.byte_headroom)',
    'IMAGE_ENCODING_QUALITIES':'serde_json::to_string(super::super::contract::IMAGE_ENCODING_QUALITIES).unwrap()',
    'WEBP_ENCODING_EFFORT':'super::super::contract::WEBP_ENCODING_EFFORT.to_string()',
  };
  function visit(n){
    if(ts.isObjectLiteralExpression(n)){
      fragments.push('{');const seen=new Set();
      n.properties.forEach((p,i)=>{if(!ts.isPropertyAssignment(p)||!(ts.isIdentifier(p.name)||ts.isStringLiteral(p.name))||/^\d/.test(p.name.text)||seen.has(p.name.text))throw Error('Unsupported variant descriptor field');
        seen.add(p.name.text);fragments.push((i?',':'')+JSON.stringify(p.name.text)+':');visit(p.initializer);});
      fragments.push('}');
    }else if(ts.isArrayLiteralExpression(n)){fragments.push('[');n.elements.forEach((e,i)=>{if(i)fragments.push(',');visit(e);});fragments.push(']');}
    else if(ts.isStringLiteral(n)){fragments.push(JSON.stringify(n.text));}
    else {const value=inputs[n.getText(t)];if(!value)throw Error('Unknown variant descriptor input '+n.getText(t));flush();ops.push('out.push_str(&('+value+'));');}
  }
  visit(expression);flush();return ops.join('\n');
}
export function compressionContract(sources){
  const t=parse(limiterPath,sources);
  const f=t.statements.find(s=>ts.isFunctionDeclaration(s)&&s.name.text==='compressionFailure');
  const expression=f?.body?.statements[0]?.expression?.whenFalse;
  if(!expression||!ts.isNewExpression(expression)||expression.expression.getText(t)!=='Error'||!ts.isStringLiteral(expression.arguments?.[0]))throw Error('Unknown compression error');
  const msg=expression.arguments[0],normalized=t.text.slice(0,msg.getStart(t))+"'message'"+t.text.slice(msg.end);
  const hash=createHash('sha256').update(printer.printFile(ts.createSourceFile(limiterPath,normalized,ts.ScriptTarget.Latest,true))).digest('hex');
  if(hash!=='da76d1e94bbc5158e70484caddec58cd500618f8f9187b6cac1b42d07121ff15')throw Error('Unreviewed compression queue '+hash);
  return 'pub(super) const REJECTION:&str='+rustString(msg.text)+';\n';
}
export function requestContract(sources){
  const t=parse(requestPath,sources),idx=parse(indexPath,sources);
  const constants=new Map(),functions=new Map();
  for(const file of [t,idx])for(const s of file.statements){
    if(ts.isVariableStatement(s))for(const d of s.declarationList.declarations)constants.set(d.name.text,d.initializer);
    if(ts.isFunctionDeclaration(s))functions.set(s.name.text,s);
  }
  const version=constants.get('REQUEST_IMAGE_TRANSFORM_VERSION');
  if(!ts.isStringLiteral(version))throw Error('Missing request transform version');
  const fn=functions.get('descriptor'),call=fn.body.statements[0].expression;
  if(call.expression?.getText(t)!=='JSON.stringify'||call.arguments.length!==1)throw Error('Unsupported request descriptor serialization');
  const output=['use super::{AttachmentRef,Target,ResizePolicy,number};',
    'pub const TRANSFORM_VERSION:&str='+rustString(version.text)+';',
    'pub(super) fn descriptor(attachment:&AttachmentRef,target:&Target,policy:ResizePolicy)->String{let mut out=String::new();',
    descriptor(call.arguments[0],t),'out','}'];
  const changes=[[version.getStart(t),version.end,"'version'"],[call.arguments[0].getStart(t),call.arguments[0].end,'{}']];
  const fnCache=functions.get('cachePath').body.statements[0].expression;
  const [root,dir,slice,hash]=fnCache.arguments;
  if(fnCache.expression.getText(t)!=='join'||root.getText(t)!=='root'||hash.getText(t)!=='hash'||!ts.isStringLiteral(dir)||!/^[\w-]+$/.test(dir.text)||slice.expression.getText(t)!=='hash.slice'||slice.arguments[0].getText(t)!=='0')throw Error('Unknown request cache path');
  const shard=Number(slice.arguments[1].getText(t));if(!Number.isSafeInteger(shard)||shard<1||shard>64)throw Error('Invalid variant shard width');
  output.push('pub(super) fn cache_path(root:&std::path::Path,hash:&str)->std::path::PathBuf{root.join('+rustString(dir.text)+').join(&hash[..'+shard+']).join(hash)}');
  changes.push([dir.getStart(t),dir.end,"'dir'"],[slice.arguments[1].getStart(t),slice.arguments[1].end,'1']);
  for(const key of ['DEFAULT_REQUEST_IMAGE_MIN_SHRINK_FACTOR','DEFAULT_REQUEST_IMAGE_BYTE_HEADROOM']){
    const v=constants.get(key);if(!ts.isNumericLiteral(v)||!Number.isFinite(Number(v.text)))throw Error('Invalid request resize setting');
    output.push('pub(super) const '+key+':f64='+Number(v.text)+'_f64;');
  }
  const helpers=idx.statements.filter(s=>s.name&&['abortReason','SharedRequest'].includes(s.name.text));
  const store=idx.statements.find(s=>ts.isClassDeclaration(s)&&s.name?.text==='LocalAttachmentStore');
  const members=store.members.filter(m=>m.name&&['readImageRequest','requestVersion'].includes(m.name.text));
  if(helpers.length!==2||members.length!==2)throw Error('Missing shared request implementation');
  const reviewed=helpers.map(s=>s.getText(idx)).join('\n')+'\nclass Store {'+members.map(m=>m.getText(idx)).join('\n')+'}';
  const parsed=ts.createSourceFile(indexPath,reviewed,ts.ScriptTarget.Latest,true);
  const sharedHash=createHash('sha256').update(printer.printFile(parsed)).digest('hex');
  if(sharedHash!=='2129679d8cfd8fcea064c5c0e920cb97d752273044a01aa00c613da86d41f49f')throw Error('Unreviewed shared request flow '+sharedHash);
  let text=t.text;for(const [a,b,value] of changes.sort((a,b)=>b[0]-a[0]))text=text.slice(0,a)+value+text.slice(b);
  const normal=ts.createSourceFile(requestPath,text,ts.ScriptTarget.Latest,true);
  const actual=createHash('sha256').update(printer.printFile(normal)).digest('hex');if(actual!==proof)throw Error('Unreviewed request-image flow '+actual);
  return output.join('\n')+'\n';
}
