// Generates desktop/ipc-contract.json: every IPC channel of the pinned Electron
// shell, read with the TypeScript AST, joined to the Tauri implementation that
// replaces it. The port side is a reviewed route table checked against the
// current Rust and JS sources, so the JSON doubles as the porting checklist.
//
//   node tools/desktop-ipc-contract.mjs <original repo>          write the table
//   node tools/desktop-ipc-contract.mjs <original repo> --check  compare only
import {ORIGINAL_REPO} from './sibling-repos.mjs';
import ts from 'typescript';
import {execFileSync} from 'node:child_process';
import {existsSync,readFileSync,readdirSync,writeFileSync} from 'node:fs';
import {dirname,join} from 'node:path';
import {fileURLToPath} from 'node:url';

export const REVISION='841f76d3c51966375ebed9b25512ebce4ac02079';
export const contractTarget='desktop/ipc-contract.json';
const ORIGIN='apps/desktop/src/';
const root=join(dirname(fileURLToPath(import.meta.url)),'..');

/** @returns pinned `apps/desktop/src/**.ts` sources of the original repository. */
export function originalSources(repo,revision=REVISION) {
  const git=(...args)=>execFileSync('git',['-C',repo,...args],{encoding:'utf8',maxBuffer:64*1024*1024});
  const paths=git('ls-tree','-r','--name-only',revision,ORIGIN).split('\n')
    .filter(p=>p.endsWith('.ts')&&!p.endsWith('.d.ts')&&!/\.test\.ts$/.test(p));
  return new Map(paths.map(p=>[p,git('show',`${revision}:${p}`)]));
}

const flat=t=>t.replace(/\s+/g,' ').trim();
const clip=(t,n=220)=>{t=flat(t);return t.length>n?t.slice(0,n-1)+'…':t;};
const nameOf=e=>ts.isIdentifier(e)||ts.isPrivateIdentifier(e)?e.text:ts.isPropertyAccessExpression(e)?e.name.text:undefined;
const SENDER=/^(assert\w*|fromProductDocument|owned|assertOwner)$/;

/** Constant channel tables: `export const X_IPC = {key: 'channel'} as const`. */
function constants(sources) {
  const rows=[];
  for(const [path,text] of sources){
    const file=ts.createSourceFile(path,text,ts.ScriptTarget.Latest,true);
    for(const statement of file.statements){
      if(!ts.isVariableStatement(statement))continue;
      for(const d of statement.declarationList.declarations){
        if(!ts.isIdentifier(d.name)||!/_IPC$/.test(d.name.text)||!d.initializer)continue;
        let init=d.initializer;
        while(ts.isAsExpression(init)||ts.isSatisfiesExpression?.(init))init=init.expression;
        if(!ts.isObjectLiteralExpression(init))continue;
        for(const p of init.properties)
          if(ts.isPropertyAssignment(p)&&ts.isStringLiteralLike(p.initializer))
            rows.push({group:d.name.text,key:p.name.getText(file),channel:p.initializer.text,declaredIn:path,
              line:file.getLineAndCharacterOfPosition(p.getStart(file)).line+1});
      }
    }
  }
  return rows;
}

function platformGuard(node) {
  for(let n=node;n.parent;n=n.parent){
    const p=n.parent;
    if(ts.isIfStatement(p)&&p.thenStatement===n&&/process\.platform/.test(p.expression.getText()))return flat(p.expression.getText());
    if(ts.isConditionalExpression(p)&&p.whenTrue===n&&/process\.platform/.test(p.condition.getText()))return flat(p.condition.getText());
  }
}

function exposure(node) {
  const names=[];
  for(let n=node.parent;n;n=n.parent){
    if((ts.isPropertyAssignment(n)||ts.isMethodDeclaration(n)||ts.isShorthandPropertyAssignment(n))&&n.name)names.unshift(n.name.getText());
    if(ts.isCallExpression(n)&&nameOf(n.expression)==='exposeInMainWorld'&&n.arguments[0]&&ts.isStringLiteralLike(n.arguments[0]))
      return [n.arguments[0].text,...names].join('.');
    if(ts.isFunctionDeclaration(n)&&n.name)return `${n.name.text}()`+(names.length?'.'+names.join('.'):'');
  }
  return names.join('.')||undefined;
}

// Validation and failures in source order: guards that mention an IPC argument,
// sender assertions, parse/is helpers and every thrown message.
function handlerFacts(fn,file) {
  const params=fn.parameters.map(p=>p.name.getText(file));
  const [eventName,...args]=params;
  const mentions=t=>args.some(a=>new RegExp(`\\b${a}\\b`).test(t));
  const senderChecks=[],validation=[],errors=[],replies=[];
  const visit=n=>{
    if(n!==fn&&(ts.isFunctionLike(n))&&!ts.isArrowFunction(n.parent??n))return;
    if(ts.isCallExpression(n)){
      const callee=nameOf(n.expression);
      if(callee&&SENDER.test(callee)&&n.arguments.some(a=>a.getText(file)===eventName))
        senderChecks.push(clip(n.getText(file),120));
      else if(callee&&/^(is|parse)[A-Z]/.test(callee)&&n.arguments.some(a=>mentions(a.getText(file))))
        validation.push(clip(n.getText(file),120));
    }
    if(ts.isIfStatement(n)){
      const cond=n.expression.getText(file);
      if(eventName&&new RegExp(`\\b${eventName}\\.(sender|senderFrame)\\b`).test(cond))senderChecks.push('inline: '+clip(cond,160));
      else if(mentions(cond))validation.push(clip(cond,200));
    }
    if(ts.isThrowStatement(n)){
      const message=n.expression&&ts.isNewExpression(n.expression)&&n.expression.arguments?.[0];
      errors.push(message&&ts.isStringLiteralLike(message)?message.text:clip(n.expression?.getText(file)??'throw',100));
    }
    if(ts.isReturnStatement(n)&&n.expression&&nearestFunction(n)===fn)replies.push(clip(n.expression.getText(file),160));
    ts.forEachChild(n,visit);
  };
  visit(fn.body);
  let reply=fn.type?clip(fn.type.getText(file)):undefined;
  if(!ts.isBlock(fn.body))replies.push(clip(fn.body.getText(file),160));
  return {parameters:params,senderChecks:[...new Set(senderChecks)],validation:[...new Set(validation)],
    errors:[...new Set(errors)],reply:reply??(replies.length?[...new Set(replies)].join(' | '):'void')};
}
function nearestFunction(n) {
  for(let p=n.parent;p;p=p.parent)if(ts.isFunctionLike(p))return p;
}

/** Every main handler, main→renderer send and preload call per channel. */
export function extractOriginal(sources) {
  const table=constants(sources);
  const byRef=new Map(table.map(r=>[`${r.group}.${r.key}`,r]));
  const channels=new Map(table.map(r=>[r.channel,{...r,handlers:[],mainSends:[],renderer:[]}]));
  const diagnostics=[];
  for(const [path,text] of sources){
    const file=ts.createSourceFile(path,text,ts.ScriptTarget.Latest,true);
    const preload=/\/preload[^/]*\.ts$/.test(path);
    const line=n=>file.getLineAndCharacterOfPosition(n.getStart(file)).line+1;
    const visit=n=>{
      if(ts.isCallExpression(n)&&ts.isPropertyAccessExpression(n.expression)&&n.arguments[0]){
        const method=n.expression.name.text,receiver=n.expression.expression.getText(file);
        const ref=ts.isPropertyAccessExpression(n.arguments[0])?n.arguments[0].getText(file):undefined;
        const row=ref&&byRef.get(ref),target=row&&channels.get(row.channel);
        if(target){
          const site={path:path.slice(ORIGIN.length),line:line(n)};
          const guard=platformGuard(n);
          if(guard)site.platform=guard;
          if(receiver==='ipcMain'&&['handle','on','once'].includes(method)){
            const fn=n.arguments[1];
            const facts=fn&&(ts.isArrowFunction(fn)||ts.isFunctionExpression(fn))?handlerFacts(fn,file):{};
            target.handlers.push({...site,method,...facts});
          } else if(/ipcRenderer|^ipc$/.test(receiver)&&['invoke','send','sendSync','on','once'].includes(method)){
            target.renderer.push({...site,method,exposes:exposure(n)});
          } else if(method==='send'&&!preload){
            target.mainSends.push({...site,receiver:clip(receiver,80)});
          } else if(method==='send'){
            target.renderer.push({...site,method,exposes:exposure(n)});
          } else if(!['removeHandler','off','removeListener','removeAllListeners'].includes(method))
            diagnostics.push({...site,reason:`unclassified ${receiver}.${method}`});
        }
      }
      ts.forEachChild(n,visit);
    };
    visit(file);
  }
  for(const row of channels.values()){
    const methods=new Set(row.renderer.map(r=>r.method));
    row.direction=row.handlers.some(h=>h.method==='handle')||methods.has('invoke')?'invoke':
      methods.has('sendSync')?'send-sync':row.handlers.length||methods.has('send')?'send':
      row.mainSends.length||methods.has('on')?'event':'unused';
  }
  return {channels:[...channels.values()],diagnostics};
}

// ---------------------------------------------------------------------------
// Port side. Each route names the transport that replaces one Electron channel.
// command: Tauri command + build manifest + capability + a JS caller.
// event:   Rust emitter file containing the name, JS listener file.
// eval:    Rust file that evaluates an included script in the document.
// native:  original HTML surface replaced by a native Rust mechanism.
const cmd=(command,bridge,extra={})=>({kind:'command',command,bridge,...extra});
const evt=(event,emitter,listener,extra={})=>({kind:'event',event,emitter,listener,...extra});
const evl=(rust,script,extra={})=>({kind:'eval',rust,script,...extra});
const nat=(rust,token,extra={})=>({kind:'native',rust,token,...extra});
const missing=reason=>({kind:'missing',reason});

const FILE_ACTIONS='dshDesktop.fileActions is exposed by app/src/browser-host.js, but the ui-file-actions client plugin (packages/client/ui-file-actions/src/client/index.ts) that reads it is not in the port, so no product UI calls it yet. http(s) saves are fetched natively without Chromium session cookies.';
const WELCOME_SIGN_IN='Validated and routed, but welcome_flow.rs stubs the result: start and copy-link reject (no account sign-in service or login link), cancel returns the current account view without a live attempt.';
export const ROUTES={
  'dsh-desktop:file-save':cmd('shell_file_save',['app/src/desktop-file-actions.js'],{partial:FILE_ACTIONS}),
  'dsh-desktop:clipboard-image-read':cmd('shell_clipboard_image_read',['app/src/desktop-file-actions.js'],{partial:FILE_ACTIONS}),
  'dsh-desktop:shortcuts-input':evt('dsh-desktop:shortcuts-input',null,{file:'app/src/product-keyboard.js',token:'channels.shortcutsInput'},
    {partial:'Main-document keys are routed in the page (product-keyboard.js) and guest keys arrive on the native browser key channel (browser_keyboard_windows.rs). No Rust code emits this event, so the macOS application-menu Close packet (kind "menu") has no producer.',
      replacedBy:[{file:'app/src/product-keyboard.js',token:'router.route('},{file:'desktop/src/browser_keyboard_windows.rs',token:'GuestShortcut'}]}),
  'dsh-desktop:shortcuts-close-window':cmd('shortcuts_close_window',['app/src/product-keyboard.js']),
  'dsh-desktop:shortcuts-get':cmd('shortcuts_get',['app/src/shortcut-host.js']),
  'dsh-desktop:shortcuts-edit':cmd('shortcuts_edit',['app/src/shortcut-host.js']),
  'dsh-desktop:shortcuts-changed':evt('dsh-desktop:shortcuts-changed',{file:'desktop/src/shortcut_host.rs',token:'crate::shortcut_ipc::CHANGED'},{file:'app/src/shell/electron-cleanup.js',token:'"dsh-desktop:shortcuts-changed"'}),
  'dsh-desktop:shortcuts-recording':cmd('shortcuts_recording',['app/src/shortcut-host.js']),
  'dsh-desktop:boot':cmd('shell_boot_ready',['desktop/src/renderer_boot.js']),
  'dsh-desktop:enter-workspace':evl('desktop/src/welcome_flow.rs','desktop/src/welcome_focus.js'),
  'dsh-desktop:onboarding-active':cmd('shell_onboarding_active',['desktop/src/onboarding_bridge.js']),
  'dsh-desktop:onboarding-api-key':cmd('shell_onboarding_api_key',['desktop/src/onboarding_bridge.js']),
  'dsh-desktop:boot-failed':cmd('shell_boot_failed',['desktop/src/renderer_boot.js']),
  'dsh-desktop:browser-acquire':cmd('browser_acquire',['app/src/browser-host.js']),
  'dsh-desktop:browser-release':cmd('browser_release',['app/src/browser-host.js']),
  'dsh-desktop:browser-open-requested':evt('dsh-desktop:browser-open-requested',{file:'desktop/src/browser_popup_windows.rs',token:'OPEN_REQUESTED'},{file:'app/src/browser-host.js',token:'DESKTOP_IPC.browserOpenRequested'},{platform:'windows'}),
  'dsh-desktop:directory-pick':cmd('pick_directory',['app/src/desktop.js']),
  'dsh-desktop:file-drag-prepare':cmd('file_drag_prepare',['app/src/desktop-file-drag.js']),
  'dsh-desktop:file-drag-cancel':cmd('file_drag_cancel',['app/src/shell/electron-cleanup.js']),
  'dsh-desktop:file-drag-start':cmd('file_drag_start',['app/src/desktop-file-drag.js']),
  'dsh-desktop:file-drag-release':cmd('file_drag_release',['app/src/shell/electron-cleanup.js']),
  'dsh-desktop:device-info':cmd('shell_device_info',['app/src/browser-host.js']),
  'dsh-desktop:locale-bootstrap':cmd('shell_startup_language',['app/src/main.js']),
  'dsh-desktop:locale-changed':cmd('shell_tray_language',['app/src/desktop-language.js']),
  'dsh-desktop:updates-channel-get':cmd('shell_update_channel',['app/src/desktop-update-channel.js']),
  'dsh-desktop:updates-channel-set':cmd('shell_update_channel_set',['app/src/desktop-update-channel.js']),
  'dsh-desktop:updates-channel-changed':evt('dsh-desktop:updates-channel-changed',{file:'desktop/src/update_channel.rs',token:'CHANGED'},{file:'app/src/desktop-update-channel.js',token:"'dsh-desktop:updates-channel-changed'"}),
  'dsh-desktop:updates-status':cmd('shell_update_status',['app/src/browser-host.js']),
  'dsh-desktop:updates-open':cmd('shell_update_open',['app/src/browser-host.js']),
  'dsh-desktop:updates-presentation':evt('desktop:update-presentation',{file:'desktop/src/update_feed.rs',token:'EVENT'},{file:'app/src/browser-host.js',token:"'desktop:update-presentation'"}),
  'dsh-desktop:native-theme-set':cmd('shell_native_theme',['app/src/main.js']),
  'dsh-desktop:window-fullscreen':evl('desktop/src/shell_window.rs','desktop/src/primary_fullscreen.js'),
  'dsh-desktop:windows-appearance':cmd('shell_windows_appearance',['desktop/src/windows_caption.js'],{platform:'windows'}),
  'dsh-desktop:windows-menu':missing('The port keeps the native Windows caption, so the Electron frameless caption menubar (Application/Edit popups that replay editing keys) has no Tauri surface yet.'),
  'dsh-desktop:shared-texture':missing('Electron sharedTexture import into the renderer has no Tauri/WebView2 equivalent in the port; frame forwarding textures are not presented.'),
  'dsh-desktop:shared-texture-imported':missing('Renderer import acknowledgement of the shared-texture transfer; see dsh-desktop:shared-texture.'),
  'dsh-desktop:shared-texture-released':missing('Renderer release acknowledgement of the shared-texture transfer; see dsh-desktop:shared-texture.'),
  'dsh-platform:bootstrap':missing('The Platform account view (usage / top-up WebContentsView with its own preload) is not ported.'),
  'dsh-platform:locale-changed':missing('Platform account view locale push; the view is not ported.'),
  'dsh-platform:open':missing('Platform account view open(page, bounds); the view is not ported.'),
  'dsh-platform:bounds':missing('Platform account view bounds; the view is not ported.'),
  'dsh-platform:close':missing('Platform account view close; the view is not ported.'),
  'dsh-desktop:mandatory-status':cmd('mandatory_update_status',['app/src/MandatoryUpdate.svelte']),
  'dsh-desktop:mandatory-action':cmd('mandatory_update_action',['app/src/MandatoryUpdate.svelte']),
  'dsh-desktop:mandatory-state':nat('desktop/src/mandatory_update_window.rs','"desktop:mandatory-update-status"',
    {note:'Pushed as a DOM CustomEvent by webview eval into the owned mandatory-update window.',listener:{file:'app/src/MandatoryUpdate.svelte',token:'statusEvent'}}),
  'dsh-update-dialog:status':nat('desktop/src/update_configuration.rs','native_dialog::choose_owned',{platform:'windows',note:'The HTML update dialog surface is replaced by owned native task dialogs.'}),
  'dsh-update-dialog:changed':nat('desktop/src/update_configuration.rs','native_dialog::choose_owned',{platform:'windows',note:'Native dialogs carry their own choices; no view push is needed.'}),
  'dsh-update-dialog:respond':nat('desktop/src/update_configuration.rs','native_dialog::choose_owned',{platform:'windows',note:'The native dialog returns the chosen button directly.'}),
  'dsh-welcome:save-api-key':cmd('welcome_action',['desktop/src/welcome_preload.js'],{selector:'source::SAVE_API_KEY'}),
  'dsh-welcome:analytics':cmd('welcome_action',['desktop/src/welcome_preload.js'],{selector:'source::ANALYTICS'}),
  'dsh-welcome:analytics-enabled':cmd('welcome_action',['desktop/src/welcome_preload.js'],{selector:'source::ANALYTICS_ENABLED'}),
  'dsh-welcome:skip':cmd('welcome_action',['desktop/src/welcome_preload.js'],{selector:'source::SKIP'}),
  'dsh-welcome:start':cmd('welcome_action',['desktop/src/welcome_preload.js'],{selector:'source::START',partial:WELCOME_SIGN_IN}),
  'dsh-welcome:cancel':cmd('welcome_action',['desktop/src/welcome_preload.js'],{selector:'source::CANCEL',partial:WELCOME_SIGN_IN}),
  'dsh-welcome:copy-link':cmd('welcome_action',['desktop/src/welcome_preload.js'],{selector:'source::COPY_LINK',partial:WELCOME_SIGN_IN}),
  'dsh-welcome:take-notice':cmd('welcome_action',['desktop/src/welcome_preload.js'],{selector:'source::TAKE_NOTICE',partial:'welcome_flow.rs answers null without clearing a pending notice: no notice is produced until the account watch is ported.'}),
  'dsh-welcome:state':nat('desktop/src/welcome_window.rs','source::STATE',{note:'Pushed by webview eval into the owned Welcome window.'}),
};

// apps/desktop/src/main.ts recorded remaining scope. `anchors` must exist in the
// pinned main.ts; `port` lists product call sites that must exist for `done`.
export const OBLIGATIONS=[
  {id:'main.boot-guest-navigation',scope:'(a) other boot and guest navigation paths',
    anchors:["window.webContents.on('will-navigate'",'browserGuests.bind(window'],
    parts:[
      {part:'primary document navigation routing (app / external / deny)',port:[{file:'desktop/src/shell_window.rs',token:'shell_navigation::route(url, scheme)'}]},
      {part:'new-window requests open the system browser',port:[{file:'desktop/src/shell_window.rs',token:'.on_new_window('}]},
      {part:'guest owner navigation events reset guest leases',port:[{file:'desktop/src/main.rs',token:'GuestOwnerEvent::Navigation'}]},
      {part:'guest webview will-attach / will-navigate policy for every guest frame',port:[],pending:'Only the primary document and owner events are wired; per-guest navigation policy outside browser_loads.rs is not audited against main.ts.'},
    ]},
  {id:'main.test-authentication',scope:'(b) dedicated test authentication',
    anchors:['new DesktopPolicyTestAuth(','allowTestAuthPopupWindow'],
    parts:[
      {part:'policy configuration accepts test authentication',port:[{file:'desktop/src/mandatory_policy.rs',token:'test_authentication'}]},
      {part:'DesktopPolicyTestAuth popup window and token exchange',port:[],pending:'No Rust owner for policy-test-auth.ts; the popup consent (allow_test_auth_popup_window) is read but no window opens.'},
    ]},
  {id:'main.startup-journal-restart',scope:'(c) full startup, live management journal production and backend restart',
    anchors:['onPluginOperation(record)','operationJournal.enqueue(','restartAppHostMenu'],
    parts:[
      {part:'operation journal is created and drained at shutdown',port:[{file:'desktop/src/main.rs',token:'OperationJournal::for_desktop'},{file:'desktop/src/quit.rs',token:'operation_history::OperationJournal'}]},
      {part:'Host plugin operations are enqueued into the journal (onPluginOperation)',port:[],pending:'The in-process Host has no plugin-operation callback wired to OperationJournal::enqueue.'},
      {part:'restart the App Host from the application menu',port:[],pending:'No backend restart entry point; the Windows tray has no restart item.'},
    ]},
  {id:'main.sign-in-account-telemetry',scope:'(d) full sign-in owner, live account and expiry notifications, telemetry delivery',
    anchors:['accountBackend.watch(',"track('desktop_app_launch'","pendingWelcomeNotice = 'session-expired'"],
    parts:[
      {part:'Welcome sign-in actions (start, cancel, copy link)',port:[{file:'desktop/src/welcome_window.rs',token:'source::START'}]},
      {part:'live account watch: sign-out and expiry reopen Welcome; success enters the workspace',port:[],pending:'No account/watch or account/watchExpiry stream consumer in the desktop crate.'},
      {part:'telemetry delivery (desktop_app_launch, upgrade events)',port:[],pending:'Welcome analytics are forwarded only from the Welcome window; main-process track() events are not produced.'},
    ]},
];

// ---------------------------------------------------------------------------
const kebab=s=>s.replaceAll('_','-');
function listFiles(dir,match,skip=/(?:^|\/)(?:primitives|ported|client-modules|node_modules|dist)(?:\/|$)/) {
  const out=[];
  const walk=rel=>{
    const abs=join(root,rel);
    if(!existsSync(abs))return;
    for(const entry of readdirSync(abs,{withFileTypes:true})){
      const path=`${rel}/${entry.name}`;
      if(skip.test(path))continue;
      if(entry.isDirectory())walk(path);
      else if(match.test(entry.name))out.push(path);
    }
  };
  walk(dir);
  return out.sort();
}
export function portIndex(read=p=>existsSync(join(root,p))?readFileSync(join(root,p),'utf8'):undefined,files) {
  files??=[...listFiles('desktop/src',/\.(rs|js)$/),...listFiles('app/src',/\.(js|svelte)$/)];
  const commands=new Map();
  for(const f of files.filter(f=>f.endsWith('.rs'))){
    const text=read(f)??'';
    for(const m of text.matchAll(/#\[tauri::command(?:\([^)]*\))?\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?fn\s+(\w+)/g))
      commands.set(m[1],f);
  }
  const main=read('desktop/src/main.rs')??'';
  const handler=/generate_handler!\[([\s\S]*?)\]/.exec(main)?.[1]??'';
  const registered=new Set(handler.split(',').map(s=>s.trim().split('::').pop()).filter(Boolean));
  const build=read('desktop/build.rs')??'';
  const manifest=new Set([.../AppManifest::new\(\)\.commands\(&\[([\s\S]*?)\]\)/.exec(build)?.[1]?.matchAll(/"(\w+)"/g)??[]].map(m=>m[1]));
  const conf=JSON.parse(read('desktop/tauri.conf.json')??'{}');
  const capabilities=new Map();
  for(const c of conf.app?.security?.capabilities??[])for(const p of c.permissions??[])
    if(typeof p==='string')(capabilities.get(p)??capabilities.set(p,[]).get(p)).push(c.identifier);
  return {read,files,commands,registered,manifest,capabilities};
}
const has=(index,ref)=>!!ref&&(index.read(ref.file)??'').includes(ref.token);

export function portStatus(route,index) {
  if(!route)return {status:'missing',problems:['no reviewed port route']};
  if(route.kind==='missing')return {status:'missing',reason:route.reason};
  const problems=[],evidence={};
  if(route.kind==='command'){
    const file=index.commands.get(route.command);
    evidence.rust=file;
    if(!file)problems.push(`no #[tauri::command] fn ${route.command}`);
    if(!index.registered.has(route.command))problems.push('not in generate_handler!');
    if(!index.manifest.has(route.command))problems.push('not in build.rs AppManifest');
    const permission=`allow-${kebab(route.command)}`;
    evidence.capabilities=index.capabilities.get(permission)??[];
    if(!evidence.capabilities.length)problems.push(`no capability grants ${permission}`);
    evidence.bridge=route.bridge.filter(f=>new RegExp(`['"]${route.command}['"]`).test(index.read(f)??''));
    if(!evidence.bridge.length)problems.push(`no JS caller of ${route.command} in ${route.bridge.join(', ')}`);
    if(route.selector&&!(file&&(index.read(file)??'').includes(route.selector)))problems.push(`selector ${route.selector} not dispatched`);
  } else if(route.kind==='event'){
    if(route.emitter){
      evidence.emitter=route.emitter.file;
      if(!has(index,route.emitter))problems.push(`emitter ${route.emitter.file} lacks ${route.emitter.token}`);
      const literal=`"${route.event}"`;
      if(!index.files.some(f=>f.endsWith('.rs')&&(index.read(f)??'').includes(literal)))problems.push(`no Rust literal ${literal}`);
    }
    evidence.listener=route.listener.file;
    if(!has(index,route.listener))problems.push(`listener ${route.listener.file} lacks ${route.listener.token}`);
    for(const r of route.replacedBy??[])if(!has(index,r))problems.push(`replacement ${r.file} lacks ${r.token}`);
  } else if(route.kind==='eval'){
    evidence.rust=route.rust;evidence.script=route.script;
    const base=route.script.split('/').pop();
    if(!(index.read(route.rust)??'').includes(`include_str!("${base}")`))problems.push(`${route.rust} does not evaluate ${base}`);
    if(index.read(route.script)===undefined)problems.push(`missing ${route.script}`);
  } else if(route.kind==='native'){
    evidence.rust=route.rust;
    if(!has(index,{file:route.rust,token:route.token}))problems.push(`${route.rust} lacks ${route.token}`);
    if(route.listener&&!has(index,route.listener))problems.push(`listener ${route.listener.file} lacks ${route.listener.token}`);
  }
  const status=problems.length?'broken':route.partial?'partial':route.kind==='native'?'replaced':'implemented';
  return {status,...evidence,...(route.partial?{partial:route.partial}:{}),...(route.note?{note:route.note}:{}),
    ...(route.platform?{platform:route.platform}:{}),...(problems.length?{problems}:{})};
}

export function obligationStatus(item,index,mainText) {
  const anchors=item.anchors.map(a=>({text:a,present:mainText===undefined?null:mainText.includes(a)}));
  const parts=item.parts.map(p=>{
    const missingRefs=p.port.filter(r=>!has(index,r)).map(r=>`${r.file}: ${r.token}`);
    const done=p.port.length>0&&!missingRefs.length;
    return {part:p.part,status:done?'done':'pending',port:p.port.map(r=>r.file),...(p.pending?{pending:p.pending}:{}),...(missingRefs.length?{missingRefs}:{})};
  });
  return {id:item.id,scope:item.scope,status:parts.every(p=>p.status==='done')?'done':parts.some(p=>p.status==='done')?'partial':'pending',anchors,parts};
}

export function buildContract({original,index=portIndex(),mainText}) {
  const rows=original.channels.map(row=>{
    const port=portStatus(ROUTES[row.channel],index);
    const route=ROUTES[row.channel];
    return {channel:row.channel,group:row.group,key:row.key,declaredIn:row.declaredIn.slice(ORIGIN.length),direction:row.direction,
      original:{handlers:row.handlers,mainSends:row.mainSends,renderer:row.renderer},
      port:{kind:route?.kind??'missing',...(route?.command?{command:route.command}:{}),...(route?.event?{event:route.event}:{}),...port}};
  });
  const count=s=>rows.filter(r=>r.port.status===s).length;
  return {
    generatedBy:'tools/desktop-ipc-contract.mjs',revision:REVISION,
    summary:{channels:rows.length,implemented:count('implemented'),replaced:count('replaced'),partial:count('partial'),
      broken:count('broken'),missing:count('missing'),
      missingChannels:rows.filter(r=>['missing','broken'].includes(r.port.status)).map(r=>r.channel)},
    channels:rows,
    obligations:OBLIGATIONS.map(o=>obligationStatus(o,index,mainText)),
    diagnostics:original.diagnostics,
    unroutedRoutes:Object.keys(ROUTES).filter(c=>!rows.some(r=>r.channel===c)),
  };
}

export const serialize=contract=>JSON.stringify(contract,null,2)+'\n';

if(process.argv[1]===fileURLToPath(import.meta.url)){
  const args=process.argv.slice(2);
  const flags=args.filter(arg=>arg.startsWith('--')),positional=args.filter(arg=>!arg.startsWith('--'));
  const unknown=flags.filter(flag=>flag!=='--check');
  const repo=positional[0]??process.env.DSH_ORIGINAL_REPO??ORIGINAL_REPO;
  if(unknown.length||positional.length>1){
    console.error('usage: node tools/desktop-ipc-contract.mjs [original repo] [--check]');process.exit(2);
  }
  const sources=originalSources(repo);
  const contract=buildContract({original:extractOriginal(sources),mainText:sources.get(ORIGIN+'main.ts')});
  const text=serialize(contract),target=join(root,contractTarget);
  if(flags.includes('--check')){
    const same=existsSync(target)&&readFileSync(target,'utf8')===text;
    console.log(same?'desktop IPC contract is current':'desktop IPC contract is stale');
    process.exit(same?0:1);
  }
  writeFileSync(target,text);
  console.log(JSON.stringify(contract.summary));
}
