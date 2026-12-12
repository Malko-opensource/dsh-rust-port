import {createHash} from 'node:crypto';
import {electronLifecycleShapes} from './electron-lifecycle-shapes.mjs';
import {browserHostDigest,existingLocalCommand} from './electron-preload-carriers.mjs';
import {createListenerOwner} from './electron-listener-owner.mjs';
import {renderListenerBody} from './electron-preload-listeners.mjs';

const base='apps/desktop/src/';
const preload=base+'preload-app.ts',drag=base+'file-drag.ts',keyboard=base+'keyboard.ts';
const sourceBlobs={
  [preload]:'428266a886aacfe4378663ffb262a8681248de42',
  [drag]:'33478e6e2181d709e2a1d827dbafb7edbf25ce83',
  [base+'file-drag-files.ts']:'b659b757c03d1affbe609e263c72c26835be8760',
  [keyboard]:'b0fc7850ae4e4bac1effead32755db3ceb947ee4',
  [base+'main.ts']:'c90a1101df97942edd347de0a76fbcdd791642a1',
  [base+'ipc.ts']:'974d4249220179feab7c3e5da3861986a1782831',
};
export const electronCleanupSources=Object.keys(sourceBlobs);
export const electronCleanupTarget='app/src/shell/electron-cleanup.js';
const ports={
  'desktop/src/file_drag_files.rs':'8c708bdca17f547b81c7e62a1cb23c55285a094250e7bd0d2dc9048a8d859193',
  'desktop/src/file_drag.rs':'97e1607b46cab98ef2c1b681a59e9b763b8af2d419f2a3b5078fadcb6507c162',
  'desktop/src/shell_navigation.rs':'21731a6e537dcc3df8e7bed2f1d44c75383630d15752804a3a2b99cf789682b3',
  'desktop/src/shortcut_host.rs':'1ae4947636b0b2afe41365c88a73ab8f46073b54e0b5ad396220528211f3dae7',
  'desktop/src/shortcut_ipc.rs':'d0193554dbf2cb894b74a67044a3451446cd169710159a03e29002431c32df7b',
  'app/src/browser-host.js':browserHostDigest,
  'app/src/shortcut-host.js':'476d8cadc0a53b6a2f4722fa86cbb8ff56ab3e68a7e3a3e97dc6b57249c1e2da',
  'app/src/desktop-file-drag.js':'19d0e6bd2a4ec7aa24ff01d523baed2f6aeb4de43bd7963be7b59118b712474d',
};
const releases=[
  {name:'cancel',channel:'dsh-desktop:file-drag-cancel',command:'file_drag_cancel',field:'requestId',codec:'utf16'},
  {name:'release',channel:'dsh-desktop:file-drag-release',command:'file_drag_release',field:'handle',codec:'string'},
];
function fail(message){throw Error('Electron cleanup: '+message);}
function one(rows,accept,message){const matches=rows.filter(accept);if(matches.length!==1)fail(message);return matches[0];}
const hash=s=>createHash('sha256').update(s.replaceAll('\r\n','\n')).digest('hex');
export function verifyElectronCleanupOwners(sources,read){
  // These original owners establish the caller frame/origin, lifetime, main
  // authorization and teardown. AST matches elsewhere never grant a command.
  for(const [path,sha]of Object.entries(sourceBlobs)){
    const bytes=sources.get(path);if(bytes==null)fail('missing original '+path);
    const b=Buffer.from(bytes),digest=createHash('sha1').update('blob '+b.length+'\0').update(b).digest('hex');
    if(digest!==sha)fail('original owner changed '+path);
  }
  for(const [path,sha]of Object.entries(ports))if(hash(read(path)??'')!==sha)fail('native owner changed '+path);
  const primary=read('desktop/src/shell_window.rs')?.match(/^pub\(crate\) fn primary_document\([^]*?^\}/m)?.[0];
  if(!primary||hash(primary)!=='0d134ac835a41851d7934400e669eb95a7368c7b3468119ef0f877e87ed500c1')fail('missing primary document proof');
  const config=JSON.parse(read('desktop/tauri.conf.json')),caps=config.app.security.capabilities;
  const auth=one(caps,c=>c.identifier==='workspace-window','workspace capability');
  if(auth.remote!==undefined||auth.local===false||auth.webviews?.length!==1||auth.webviews[0]!=='main'||auth.windows!==undefined||
    !['core:event:allow-listen','core:event:allow-unlisten'].every(p=>auth.permissions.includes(p)))fail('document event capability');
  for(const command of releases.map(r=>r.command).concat(['shortcuts_get','shortcuts_edit'])){
    const permit='allow-'+command.replaceAll('_','-'),module=command.startsWith('file_drag')?'file_drag':'shortcut_host';
    if(!existingLocalCommand(read,{module,capability:auth.identifier,webview:'main'},command)||
      caps.some(c=>c!==auth&&c.permissions?.some(p=>(typeof p==='string'?p:p.identifier)===permit)))fail('native command scope '+command);
  }
  if(!/WindowEvent::Destroyed\)\s*\{\s*if window\.label\(\) == "main" \{\s*file_drag::reset\(window\.app_handle\(\)\);/.test(read('desktop/src/main.rs'))||
    !read('desktop/src/backend.rs').includes('crate::file_drag::reset(app.as_ref());'))fail('native transfer lifetime');
}

// Render only the checked, ignored-rejection form. The approved caller
// supplies its codecs. This helper is build time only and owns no IPC access.
export function renderDetachedInvocation(shape,{exportName,parameters,call}){
  if(parameters.length!==shape.arity||shape.indices.some(i=>!Number.isInteger(i)||i<0||i>=parameters.length))fail('invalid detached projection');
  return 'export function '+exportName+'('+parameters.join(', ')+'){\n  void ('+call(shape.indices.map(i=>parameters[i]))+').catch(() => {});\n}';
}
export function electronCleanup(sources,{readPort}){
  const cache=new Map();function read(path){if(!cache.has(path))cache.set(path,readPort(path)?.toString());return cache.get(path);}
  verifyElectronCleanupOwners(sources,read);
  const graph=electronLifecycleShapes(sources),bindings=[],pieces=[
    '// Generated from fixed Electron preload and native owner contracts.',
    "import {invoke} from '@tauri-apps/api/core';","import {listen} from '@tauri-apps/api/event';",
    'const units=text=>Array.from({length:text.length},(_,i)=>text.charCodeAt(i));',
  ];
  for(const policy of releases){
    const row=one(graph.releases,r=>r.path===preload&&r.channel===policy.channel&&r.name===policy.name,'missing detached call '+policy.name);
    const atChannel=r=>r.path===drag&&r.channel===row.channel;
    const handler=one(graph.handlers,atChannel,'missing native source handler '+policy.name);
    const removal=one(graph.removals,atChannel,'missing handler teardown '+policy.name);
    if(row.arity!==1||row.indices.join(',')!=='0')fail('release argument shape '+row.name);
    pieces.push(renderDetachedInvocation(row,{exportName:row.name,parameters:['value'],call:([v])=>{
      const encoded=policy.codec==='utf16'?'units('+v+')':v;
      return "typeof "+v+" === 'string' ? invoke("+JSON.stringify(policy.command)+", {"+policy.field+': '+encoded+'}) : Promise.resolve()';
    }}));
    bindings.push({kind:'detached-invoke',source:preload,name:row.name,channel:row.channel,start:row.start,end:row.end,
      owner:drag,handlerStart:handler.node.getStart(),disposeStart:removal.node.getStart(),command:policy.command,webview:'main'});
  }
  const channel='dsh-desktop:shortcuts-changed';
  const row=one(graph.listeners,r=>r.path===preload&&r.channel===channel&&r.paired&&r.body==='discard-event-forward-payload','missing subscription');
  const publish=one(graph.publications,r=>r.path===keyboard&&r.channel===channel,'missing native source publisher');
  if(row.payloadParameters!==1||row.payloadIndices.join(',')!=='0')fail('unexpected event payload');
  pieces.push(createListenerOwner.toString(),
    'export function shortcutChangeListeners(){',
    '  const owner=createListenerOwner(deliver=>listen('+JSON.stringify(channel)+", event=>deliver(event.payload), {target:{kind:'Webview',label:'main'}}));",
    '  function close(){window.removeEventListener("pagehide",hide);return owner.close();}',
    '  function hide(event){if(!event.persisted)void close().catch(error=>console.error("Shortcut cleanup failed",error));}',
    '  window.addEventListener("pagehide",hide);',
    '  return {ready:owner.ready,close,subscribe(listener) '+renderListenerBody(row,'owner','listener')+'};',
    '}');
  bindings.push({kind:'paired-listener',source:preload,name:row.name,channel,start:row.start,end:row.end,disposeStart:row.disposeStart,
    owner:keyboard,publishStart:publish.node.getStart(),webview:'main'});
  return {target:electronCleanupTarget,code:pieces.join('\n\n')+'\n',bindings,census:graph.census};
}
