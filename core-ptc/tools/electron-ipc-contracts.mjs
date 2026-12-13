import {createHash} from 'node:crypto';
import ts from 'typescript';
import {channelResolver,electronReceiver} from './electron-preload.mjs';
import {browserHostDigest,existingLocalCommand} from './electron-preload-carriers.mjs';
import {ipcTypeProgram,mainSignature,rendererSignature,samePlainType} from './electron-ipc-types.mjs';
import {matchNativeIpc,rustProofText} from './electron-ipc-rust.mjs';

export const electronIpcTarget='desktop/src/electron_ipc_contracts.rs';
const route={
  command:'shortcuts_recording',module:'shortcut_host',webview:'main',capability:'workspace-window',
  renderer:'app/src/shortcut-host.js',native:'desktop/src/shortcut_host.rs',args:[['active','bool']],reply:'()',
};
const known=new Map([['dsh-desktop:shortcuts-recording',route]]);
const hash=s=>createHash('sha256').update(s.replace(/\r\n/g,'\n')).digest('hex');
function proof(read,r) {
  // Verify the existing authenticated bridge, including the async discard of
  // Tauri's null unit result. This also protects the native owner checks.
  const native=read(r.native)?.replaceAll('crate::electron_ipc_contracts::shortcuts_recording::Active','bool')
    .replaceAll('crate::electron_ipc_contracts::shortcuts_recording::Reply','()');
  return !!native&&hash(rustProofText(native))==='7909df6dabb9c41a4cee6a8f0835fda3a0d8a6301df901117b04e6d5855fecb6'&&
    hash(read(r.renderer)??'')==='476d8cadc0a53b6a2f4722fa86cbb8ff56ab3e68a7e3a3e97dc6b57249c1e2da'&&
    hash(read('app/src/browser-host.js')??'')===browserHostDigest&&
    existingLocalCommand(read,r,r.command);
}
export function holdsShortcutRecordingCarrier(readPort) {
  return proof(readPort,route);
}

export function ipcWirePairs(sources,{packages=new Map(),paths={}}={}) {
  const {trees,checker}=ipcTypeProgram(sources,packages,paths);
  const resolve=channelResolver(sources,checker),rows=new Map(),diagnostics=[];
  for(const tree of trees){
    const path=tree.fileName;
    if(tree.parseDiagnostics.length){diagnostics.push({path,reason:'syntax-error'});continue;}
    function visit(n){
      if(ts.isCallExpression(n)){
        const e=n.expression,op=ts.isPropertyAccessExpression(e)?e.name.text:
          ts.isElementAccessExpression(e)&&ts.isStringLiteralLike(e.argumentExpression)?e.argumentExpression.text:undefined;
        if((op==='invoke'||op==='handle')&&electronReceiver(e.expression,checker,op==='invoke'?'ipcRenderer':'ipcMain')){
          const channel=n.arguments[0]&&resolve(n.arguments[0]),site={path,start:n.getStart(),operation:op};
          if(n.questionDotToken||e.flags&ts.NodeFlags.OptionalChain||typeof channel!=='string')
            diagnostics.push({...site,reason:'non-fixed-channel-or-optional'});
          else{
            if(!rows.has(channel))rows.set(channel,{channel,renderers:[],handlers:[]});
            const row=rows.get(channel);
            if(op==='invoke')row.renderers.push({...site,...rendererSignature(n,checker)});
            else row.handlers.push({...site,...mainSignature(n,checker)});
          }
        }
      }
      ts.forEachChild(n,visit);
    }
    visit(tree);
  }
  const pairs=[];
  for(const row of [...rows.values()].sort((a,b)=>a.channel<b.channel?-1:a.channel>b.channel?1:0)){
    if(row.renderers.length&&row.handlers.length)pairs.push(row);
    else diagnostics.push({...row,reason:row.handlers.length?'no-fixed-renderer':'no-fixed-handler'});
  }
  return {pairs,diagnostics};
}
function sourceBlockers(p) {
  const issues=new Set();
  if(p.handlers.length!==1)return ['ambiguous-handler'];
  const [main]=p.handlers;
  for(const caller of p.renderers){
    if(!main.args||caller.args.length!==main.args.length)issues.add('source-arity');
    else caller.args.forEach((arg,i)=>{
      const expected=main.args[i];
      if(!arg.name||arg.name!==expected.name)issues.add('argument-name-or-order');
      if(arg.type.kind==='unsupported'||expected.type.kind==='unsupported')issues.add('unsupported-source-argument');
      else if(!samePlainType(arg.type,expected.type))issues.add('source-argument-type');
    });
    if(caller.reply.kind==='unsupported'||main.reply.kind==='unsupported')issues.add('unsupported-source-result');
    else if(!samePlainType(caller.reply,main.reply))issues.add('source-result-type');
  }
  return [...issues];
}
export function electronIpcContracts(sources,{packages,paths,adapters,readPort}) {
  const {pairs,diagnostics}=ipcWirePairs(sources,{packages,paths});
  const emitted=[],cache=new Map();
  function read(path) {
    if(!cache.has(path)){
      try {cache.set(path,readPort(path)?.toString());}
      catch(e){if(e.code!=='ENOENT')throw e;cache.set(path,undefined);}
    }
    return cache.get(path);
  }
  for(const p of pairs){
    const r=known.get(p.channel);
    p.status='partial';
    p.sourceBlockers=sourceBlockers(p);
    if(p.handlers.length!==1){p.reason='ambiguous-handler';continue;}
    if(!r){
      const scoped=p.renderers.some(c=>adapters.get(c.path)?.targets.includes('desktop/src/welcome_preload.js'));
      p.reason=scoped?'private-window-carrier':'no-reviewed-public-native-boundary';continue;
    }
    if(p.handlers[0].ownerGuard?.sha256!=='07dc54570caf5386f525f087c176914de1b181708ebc048a0ee3822895876ba8'||
       !p.renderers.every(c=>adapters.get(c.path)?.targets.includes(r.renderer))||
       !adapters.get(p.handlers[0].path)?.targets.includes(r.native)||!proof(read,r)){
      p.reason='unverified-native-owner-or-carrier';continue;
    }
    const results=p.renderers.map(c=>matchNativeIpc(c,p.handlers[0],read(r.native),r));
    const incomplete=results.find(s=>s.reason);
    if(incomplete){p.reason=incomplete.reason;continue;}
    Object.assign(p,{status:'typed',command:r.command,webview:r.webview,types:results[0].entries});
    emitted.push('pub(crate) mod '+r.command+' {',
      ...p.types.map(t=>'    pub(crate) type '+t.name+' = '+t.rust+';'),'}');
  }
  return {rust:['// Generated from fixed Electron IPC pairs and existing local Tauri command signatures.',...emitted,''].join('\n'),pairs,diagnostics};
}
