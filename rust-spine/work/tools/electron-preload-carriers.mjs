import {createHash} from 'node:crypto';
import ts from 'typescript';
import {inspectPreloadListeners,renderListenerBody} from './electron-preload-listeners.mjs';
import {createListenerOwner} from './electron-listener-owner.mjs';
import {forwardingShape,preloadChecker,renderForwardedInvoke} from './electron-forwarding-shape.mjs';

// These are existing port destinations. A new source file or a matching command
// spelling alone does not grant access. Each pin covers the existing carrier's
// sender/owner checks, argument and result codecs, and current implementation.
const welcome='desktop/src/welcome_preload.js',browser='app/src/browser-bridge.js';
export const browserHostDigest = '4e4c8bbf2cb9f653a84a1d46ca515fc209c66f5781812b9e4ede6ca27b294be7';
const carriers=[
  {
    target:welcome,webview:'welcome-*',capability:'native-welcome',module:'welcome_window',
    receiver:'call',table:'WELCOME_IPC',
    proof:{
      [welcome]:'d9c440cc1c68815bc734c96dcba5f192215bc68e5c05d552ab1029c6fcde99d0',
      'desktop/src/welcome_window.rs':'5ef95f979589900c338a623f310aa0be6f9510fedf1b3185533e2b729854033f',
      'desktop/src/welcome_window_contract.rs':'766d4ab4c16e3e49f779817d34f5d409383b1df83cee7480b47bdcc1b6a05804',
      'desktop/src/welcome_flow.rs':'b1726794c4793578dc318cb66d2ab29889f5a6717151b13ab6bb6c5a4c3769c2',
    },
    routes:[
      ['dsh-welcome:analytics-enabled','analyticsEnabled','analyticsEnabled',0,'welcome_action'],
      ['dsh-welcome:skip','skip','skip',0,'welcome_action'],
      ['dsh-welcome:save-api-key','saveApiKey','saveApiKey',1,'welcome_action'],
    ],
    event:{channel:'dsh-welcome:state',key:'state',name:'onAccountState',owner:'welcomeStateListeners'},
    pending:new Map([['dsh-welcome:start','account-attempt-unavailable'],['dsh-welcome:cancel','account-attempt-unavailable'],
      ['dsh-welcome:copy-link','account-attempt-unavailable'],['dsh-welcome:take-notice','notice-source-unavailable']]),
  },
  {
    target:browser,webview:'main',capability:'workspace-window',module:'browser_guests',
    receiver:'ipcRenderer.invoke',table:'DESKTOP_IPC',frozenTable:true,
    proof:{
      [browser]:'dd6873cb10bcf63edc63769327331f542223badde8bb89dc9009f41d061e36b2',
      'app/src/browser-ipc.js':'4a639b6e70f76ebd9cd90fa048b7169da5e686e42240b7bf0d9cb593e0866f84',
      'app/src/browser-host.js':browserHostDigest,
      'desktop/src/browser_guests.rs':'8f4645f444026267efb8a4540ea85dc6a2cb0e3f276bb9c7d223f18bde40b9df',
    },
    routes:[
      ['dsh-desktop:browser-acquire','acquire','browserAcquire',1,'browser_acquire'],
      ['dsh-desktop:browser-release','release','browserRelease',1,'browser_release'],
    ],
  },
];
function hash(s){return createHash('sha256').update(s.replace(/\r\n/g,'\n')).digest('hex');}

export function existingLocalCommand(read,carrier,command) {
  const permit='allow-'+command.replaceAll('_','-');
  let caps;
  try {caps=JSON.parse(read('desktop/tauri.conf.json')).app.security.capabilities;} catch {return false;}
  const granted=Array.isArray(caps)&&caps.some(c=>typeof c==='object'&&c!==null&&c.identifier===carrier.capability&&
    c.remote===undefined&&c.local!==false&&c.windows===undefined&&c.webviews?.length===1&&c.webviews[0]===carrier.webview&&
    c.permissions?.includes(permit));
  if(!granted)return false;
  // Match actual comma-delimited entries inside the registration lists.
  const build=read('desktop/build.rs')?.match(/tauri_build::AppManifest::new\(\)\.commands\(&\[([^\]]*)\]\)/)?.[1];
  const main=read('desktop/src/main.rs')?.match(/\.invoke_handler\(tauri::generate_handler!\[([^\]]*)\]\)/)?.[1];
  const entries=list=>list?.split(',').map(x=>x.trim())??[];
  return entries(build).includes(JSON.stringify(command))&&entries(main).includes(carrier.module+'::'+command);
}

export function holdsBrowserPreloadOwners(read) {
  const carrier = carriers.find(candidate => candidate.target === browser);
  return Object.entries(carrier.proof).every(([path, digest]) =>
    path === carrier.target || hash(read(path) ?? '') === digest)
    && carrier.routes.every(([, , , , command]) => existingLocalCommand(read, carrier, command));
}
function candidates(path,js) {
  const tree=ts.createSourceFile(path,js,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
  if(tree.parseDiagnostics.length)return {calls:[],events:[]};
  const checker=preloadChecker(new Map([[path,tree]])),calls=[],events=[];
  function walk(n){
    if(ts.isCallExpression(n)&&ts.isPropertyAccessExpression(n.expression)&&
       n.expression.getText(tree)==='ipcRenderer.invoke'&&n.arguments.length&&ts.isPropertyAccessExpression(n.arguments[0])){
      const shape=forwardingShape(n,checker);
      if(shape)calls.push({node:n,shape});
    }
    if(ts.isCallExpression(n)&&ts.isPropertyAccessExpression(n.expression)&&n.expression.expression.getText()==='ipcRenderer'&&
       ['on','removeListener','off'].includes(n.expression.name.text)&&n.arguments[0]){
      events.push({node:n,operation:n.expression.name.text,channel:n.arguments[0].getText()});
    }
    ts.forEachChild(n,walk);
  }
  walk(tree);
  return {calls,events:inspectPreloadListeners(path,events,checker)};
}
export function mountedElectronForwarders(wrappers,listeners,{adapters,generated,readPort}) {
  const outputs=new Map(),cache=new Map();
  function read(path){
    if(!cache.has(path)){
      try {cache.set(path,(generated.get(path)??readPort(path))?.toString());}
      catch(e){if(e.code!=='ENOENT')throw e;cache.set(path,undefined);}
    }
    return cache.get(path);
  }
  for(const carrier of carriers){
    // The complete owning target must already have been generated for this run.
    if(!generated.has(carrier.target))continue;
    const rows=wrappers.filter(w=>adapters.get(w.path)?.targets?.includes(carrier.target));
    const eventRows=listeners.filter(w=>adapters.get(w.path)?.targets?.includes(carrier.target));
    if(!rows.length&&!eventRows.length)continue;
    const js=read(carrier.target);
    const proved=Object.entries(carrier.proof).every(([p,sha])=>{const text=read(p);return text!==undefined&&hash(text)===sha;});
    const edits=[],{calls,events}=proved?candidates(carrier.target,js):{calls:[],events:[]};
    for(const row of rows)if(carrier.pending?.has(row.channel))row.reason=carrier.pending.get(row.channel);
    for(const [channel,name,key,arity,command] of carrier.routes){
      const scoped=rows.filter(w=>w.channel===channel&&w.name===name);
      if(!scoped.length)continue;
      for(const w of scoped)w.reason='unverified-existing-carrier';
      if(!proved||!existingLocalCommand(read,carrier,command)||scoped.length!==1)continue;
      const row=scoped[0],args=row.argumentIndices;
      if(row.async||row.awaited||row.params.length!==arity||args.length!==arity||args.some((i,j)=>i!==j))continue;
      const matches=calls.filter(({node,shape})=>shape.name===name&&shape.params.length===arity&&!shape.async&&!shape.awaited&&
        shape.argumentIndices.length===args.length&&shape.argumentIndices.every((v,i)=>v===args[i])&&
        node.arguments[0].getText()===carrier.table+'.'+key);
      if(matches.length!==1)continue;
      const {node,shape}=matches[0];
      // Keep the existing carrier's receiver, owner token, ordered payload,
      // result adaptation and Promise. The imported browser table is frozen;
      // retain the actual runtime lookup for the local welcome table.
      const ch=carrier.frozenTable?JSON.stringify(channel):node.arguments[0].getText();
      const text=renderForwardedInvoke(row,carrier.receiver,ch,shape.params);
      edits.push({start:node.getStart(),end:node.end,text});
      Object.assign(row,{status:'lowered',target:carrier.target,command,webview:carrier.webview});
      delete row.reason;
    }
    if(carrier.event){
      const {channel,key,name,owner}=carrier.event;
      const original=eventRows.filter(w=>w.channel===channel&&w.name===name&&w.body==='discard-event-forward-payload');
      const target=events.filter(w=>w.channel===carrier.table+'.'+key&&w.name===name&&w.body==='discard-event-forward-payload');
      for(const row of original)row.reason='unverified-existing-event-carrier';
      if(original.length===1&&target.length===1&&existingLocalCommand(read,carrier,'welcome_action')){
        const [row]=original,[emitted]=target;
        if(row.payloadParameters===1&&JSON.stringify(row.payloadIndices)==='[0]'&&emitted.payloadParameters===1&&
           JSON.stringify(emitted.payloadIndices)==='[0]'){
          // This local native publisher is already installed before the original API.
          // The guard and native window/owner checks are covered by the reviewed port pins.
          const insertion=js.indexOf('const api = {');
          if(insertion<0)throw Error('Missing local preload API');
          const setup=[createListenerOwner.toString(),
            'const '+owner+' = createListenerOwner(deliver => {',
            '  const receive = (_event, value) => deliver(value);',
            '  listeners.add(receive);',
            '  return () => { listeners.delete(receive); };',
            '});',
            'void '+owner+'.ready().catch(() => {});',
            'window.addEventListener?.("pagehide", () => { void '+owner+'.close(); }, {once:true});',''].join('\n');
          edits.push({start:insertion,end:insertion,text:setup},
            {start:emitted.subscribeStart,end:emitted.subscribeEnd,text:renderListenerBody(row,owner,emitted.callback)});
          Object.assign(row,{status:'lowered',target:carrier.target,webview:carrier.webview,acquisition:'preinstalled-local-publisher'});
          delete row.reason;
        }
      }
    }
    if(edits.length){
      let code=js;
      for(const edit of edits.sort((a,b)=>b.start-a.start))code=code.slice(0,edit.start)+edit.text+code.slice(edit.end);
      outputs.set(carrier.target,code);
    }
  }
  return outputs;
}
