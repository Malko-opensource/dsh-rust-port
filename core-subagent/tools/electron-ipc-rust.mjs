import {samePlainType} from './electron-ipc-types.mjs';

// This reader accepts named Rust command arguments and required scalar fields.
// It never expands macros, treats comments as declarations, or infers a route
// from a TypeScript method name.
function tokens(source) {
  const re=/\s+|\/\/[^\n]*|\/\*|(?:b?r)(#*)"[\s\S]*?"\1|b?"(?:\\[\s\S]|[^"\\])*"|'(?:\\.|[^'\\\n])'|'[A-Za-z_][A-Za-z_0-9]*|[A-Za-z_][A-Za-z_0-9]*|::|->|./gy;
  const result=[];
  while(re.lastIndex<source.length){
    const m=re.exec(source);
    if(!m)throw Error('Invalid Rust input');
    if(m[0]==='/*'){
      let depth=1,i=re.lastIndex;
      while(depth&&i<source.length){
        if(source.startsWith('/*',i)){depth++;i+=2;}
        else if(source.startsWith('*/',i)){depth--;i+=2;}
        else i++;
      }
      if(depth)throw Error('Unclosed Rust comment');
      re.lastIndex=i;
    }else if(!/^\s|^\/\//.test(m[0]))result.push(m[0]);
  }
  return result;
}
export function rustProofText(source){
  const items=tokens(source);
  return JSON.stringify(items.filter((v,i)=>v!==','||![")",">","]","}"].includes(items[i+1])));
}
function group(items,start,open,close){
  if(items[start]!==open)return;
  let depth=1;
  for(let i=start+1;i<items.length;i++){
    if(items[i]===open)depth++;
    if(items[i]===close&&!--depth)return {inside:items.slice(start+1,i),end:i+1};
  }
}
function split(items){
  const fields=[];let start=0,depth=0;
  for(let i=0;i<=items.length;i++){
    if(i===items.length||items[i]===','&&depth===0){if(i>start)fields.push(items.slice(start,i));start=i+1;}
    if(['<','(','[','{'].includes(items[i]))depth++;
    if(['>',')',']','}'].includes(items[i]))depth--;
  }
  return fields;
}
function command(source,name) {
  const t=tokens(source),found=[];
  let depth=0;
  for(let i=0;i<t.length;i++){
    if(t[i]==='{')depth++;
    if(t[i]==='}')depth--;
    if(depth||t[i]!=='fn'||t[i+1]!==name)continue;
    let k=i;
    if(t[k-1]==='async')k--;
    if(t.slice(k-4,k).join('')==='pub(crate)')k-=4;
    else if(t[k-1]==='pub')k--;
    if(t.slice(k-6,k).join('')!=='#[tauri::command]'||t[k-7]===']')continue;
    const args=group(t,i+2,'(',')');
    if(!args||t[args.end]!=='->'||t[args.end+1]!=='Result')continue;
    const result=group(t,args.end+2,'<','>');if(!result||t[result.end]!=='{')continue;
    const values=split(args.inside);
    if(values.shift()?.join('')!=='webview:Webview')continue;
    const parameters=[];
    for(const field of values){
      if(field[1]!==':'||!/^[_a-z][a-z0-9_]*$/.test(field[0]))return;
      parameters.push({name:field[0],rust:field.slice(2).join('')});
    }
    const parts=split(result.inside);
    if(parts.length===2&&parts[1].join('')==='String')found.push({args:parameters,reply:parts[0].join('')});
  }
  return found.length===1?found[0]:undefined;
}
const scalars=new Map([['bool','boolean'],['String','string'],['f64','number'],['()','void']]);
function nativeType(rust,src,role,seen=new Set()) {
  if(scalars.has(rust))return {kind:scalars.get(rust)};
  if(!/^[A-Z][A-Za-z\d_]*$/.test(rust)||seen.has(rust)||seen.size>=12)return;
  const t=tokens(src);
  const positions=[];
  let depth=0;
  for(let j=0;j<t.length;j++){
    if(t[j]==='{')depth++;
    if(t[j]==='}')depth--;
    if(!depth&&t[j]==='struct'&&t[j+1]===rust)positions.push(j);
  }
  if(positions.length!==1)return;
  const i=positions[0],body=group(t,i+2,'{','}');if(!body)return;
  let at=i;
  if(t.slice(at-4,at).join('')==='pub(crate)')at-=4;
  else if(t[at-1]==='pub')at--;
  else return;
  const attrs=[];
  while(t[at-1]===']'){let l=at-2;while(l>=0&&t[l]!=='[')l--;if(t[l-1]!=='#')return;attrs.push(t.slice(l+1,at-1));at=l-1;}
  const camel=attrs.some(a=>a.join('')==='serde(rename_all="camelCase")');
  const trait=role==='arg'?'Deserialize':'Serialize';
  const directImport=t.some((v,i)=>v==='use'&&t[i+1]==='serde'&&t[i+2]==='::'&&(
    t[i+3]===trait&&t[i+4]===';'||t[i+3]==='{'&&split(group(t,i+3,'{','}')?.inside??[]).some(p=>p.length===1&&p[0]===trait)));
  const hasSerdeDerive=attrs.some(a=>a[0]==='derive'&&split(group(a,1,'(',')')?.inside??[])
    .some(p=>p.join('')==='serde::'+trait||directImport&&p.length===1&&p[0]===trait));
  if(!hasSerdeDerive||attrs.some(a=>a[0]!=='derive'&&a.join('')!=='serde(rename_all="camelCase")'))return;
  const fields=[],next=new Set([...seen,rust]);
  for(const item of split(body.inside)){
    if(item[0]==='pub'){if(item.slice(0,4).join('')==='pub(crate)')item.splice(0,4);else item.shift();}
    if(!/^[_a-zA-Z][_a-zA-Z0-9]*$/.test(item[0])||item[1]!==':')return;
    const type=nativeType(item.slice(2).join(''),src,role,next);if(!type||type.kind==='void')return;
    const name=camel?item[0].replace(/_([a-z])/g,(_,c)=>c.toUpperCase()):item[0];
    fields.push({name,type});
  }
  if(!fields.length||new Set(fields.map(f=>f.name)).size!==fields.length)return;
  return {kind:'record',fields};
}
const pascal=s=>s.replace(/(?:^|_)([a-z])/g,(_,c)=>c.toUpperCase());
export function matchNativeIpc(renderer,handler,source,route) {
  const native=command(source,route.command);
  if(!native||!handler.args||renderer.args.length!==handler.args.length||native.args.length!==renderer.args.length||route.args.length!==native.args.length)
    return {reason:'native-command-arguments'};
  const entries=[];
  function entry(label,actual,wanted,type,role){
    const alias='crate::electron_ipc_contracts::'+route.command+'::'+label;
    // A handler may already consume a generated type. The independently reviewed
    // native spelling still constrains subsequent generations.
    if(actual!==wanted&&actual!==alias)return;
    if(!samePlainType(type,nativeType(wanted,source,role)))return;
    const typename=scalars.has(wanted)?wanted:'crate::'+route.module+'::'+wanted;
    entries.push({name:label,rust:typename});return true;
  }
  for(let i=0;i<native.args.length;i++){
    const r=renderer.args[i],h=handler.args[i],n=native.args[i],[name,rust]=route.args[i];
    if(r.name!==name||h.name!==name||n.name!==name)return {reason:'argument-name-or-order'};
    if(!samePlainType(r.type,h.type))return {reason:'source-argument-type'};
    if(!entry(pascal(name),n.rust,rust,r.type,'arg'))return {reason:'native-argument-type'};
  }
  if(!samePlainType(renderer.reply,handler.reply))return {reason:'source-result-type'};
  if(!entry('Reply',native.reply,route.reply,renderer.reply,'reply'))return {reason:'native-result-type'};
  if(entries.some(e=>e.name==='Self')||new Set(entries.map(e=>e.name)).size!==entries.length)return {reason:'ambiguous-rust-type-name'};
  return {entries};
}
