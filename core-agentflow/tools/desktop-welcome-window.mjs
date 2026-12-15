import ts from 'typescript';
export const welcomeWindowSources=['apps/desktop/src/welcome-window.ts','apps/desktop/src/preload-welcome.ts','apps/desktop/src/welcome-api.ts'];
export const welcomeWindowTarget='desktop/src/welcome_window_contract.rs';
export const welcomePreloadTarget='desktop/src/welcome_preload.js';
function source(inputs,i) {
  const path=welcomeWindowSources[i], tree=ts.createSourceFile(path,inputs.get(path).toString(),ts.ScriptTarget.Latest,true);
  if(tree.parseDiagnostics.length)throw Error('Invalid welcome source '+path);
  return tree;
}
function verify(tree,...need) {
  const text=tree.getText().replace(/\s+/g,' ');
  for(const piece of need)if(!text.includes(piece))throw Error('Unreviewed welcome contract: '+piece);
}
function variables(tree){
  return new Map(tree.statements.filter(ts.isVariableStatement).flatMap(s=>[...s.declarationList.declarations].map(d=>[d.name.getText(),d])));
}
function object(node) {
  while(ts.isAsExpression(node)||ts.isParenthesizedExpression(node))node=node.expression;
  if(!ts.isObjectLiteralExpression(node))throw Error('Expected welcome options');
  return new Map(node.properties.filter(ts.isPropertyAssignment).map(p=>[p.name.getText(),p.initializer]));
}
function fn(tree,name){return tree.statements.find(n=>ts.isFunctionDeclaration(n)&&n.name?.text===name);}
function channels(tree){return Object.fromEntries([...object(variables(tree).get('WELCOME_IPC').initializer)].map(([k,v])=>[k,v.text]));}
function core(inputs) {
  const tree=source(inputs,0),opts=fn(tree,'welcomeWindowOptions').body.statements[0].expression;
  verify(opts,'useContentSize: true','center: true','resizable: false','maximizable: false','fullscreenable: false','show: false',
    'title: locale.messages.welcomeTitle','nodeIntegration: false','contextIsolation: true','sandbox: true','webSecurity: true');
  const win=opts.properties.filter(ts.isSpreadAssignment).map(p=>p.expression.expression??p.expression)
    .find(p=>ts.isConditionalExpression(p)&&p.condition.getText()==="platform === 'win32'");
  const shape=object(win.whenTrue), overlay=object(shape.get('titleBarOverlay'));
  verify(win,"titleBarStyle: 'hidden'","backgroundMaterial: 'acrylic'");
  const handlers=fn(tree,'openWelcomeWindow');
  verify(handlers,'disposeActiveHandlers?.()','event.sender !== window.webContents','event.senderFrame !== window.webContents.mainFrame',
    "window.once('closed', disposeHandlers)",'setWindowOpenHandler(', "action: 'deny'", "on('will-navigate'", 'event.preventDefault()',
    'await window.loadFile(', "if (!window.isDestroyed()) window.destroy()", 'if (active && !window.isDestroyed())','window.show()', "operations.analytics?.('auth_page_view', {})",
    "Object.keys(attributes).length === 1", "attributes.button_name === 'sign_in' || attributes.button_name === 'api-key'",
    "eventName === 'auth_page_view' || eventName === 'api_key_save_click'", 'Object.keys(attributes).length === 0',
    "!/^[\\x21-\\x7e]+$/.test(value)", "typeof id !== 'string'");
  const strings=[];
  function visit(n){if(ts.isStringLiteral(n))strings.push(n.text);ts.forEachChild(n,visit);}
  visit(handlers);
  const failure=term=>{const s=strings.find(s=>s.startsWith('desktop welcome:')&&s.includes(term));if(!s)throw Error('Missing welcome error '+term);return s;};
  const api=channels(source(inputs,2)), basic=object(opts);
  return {api, width:Number(basic.get('width').text),height:Number(basic.get('height').text),
    overlay:Number(overlay.get('height').text),symbol:overlay.get('symbolColor').text,
    color:overlay.get('color').text,asset:strings.find(x=>x.endsWith('.html')),
    errors:{FOREIGN:failure('unowned frame'),ATTRIBUTES:failure('attributes'),EVENT:failure('analytics event'),ATTEMPT:failure('attempt')}};
}
export function welcomeWindowContract(inputs) {
  const f=core(inputs);
  const row=(k,v)=>'pub(super) const '+k+': &str = '+JSON.stringify(v)+';';
  const name=k=>k.replace(/[A-Z]/g,c=>'_'+c).toUpperCase();
  return ['// Generated from the original Windows welcome window and preload channel contract.',
    'pub(super) const SIZE: (f64, f64) = ('+f.width+'.0, '+f.height+'.0);',
    row('DOCUMENT',f.asset),...Object.entries(f.api).map(([k,v])=>row(name(k),v)),...Object.entries(f.errors).map(([k,v])=>row(k,v)),''].join('\n');
}
export function welcomePreload(inputs) {
  const f=core(inputs), pre=source(inputs,1);
  verify(pre,"contextBridge.exposeInMainWorld('dshWelcome', api)",'if (await api.analyticsEnabled()) await ipcRenderer.invoke',
    'ipcRenderer.on(WELCOME_IPC.state, receive)', 'ipcRenderer.removeListener(WELCOME_IPC.state, receive)');
  const obj=variables(pre).get('api').initializer.getText();
  const def=ts.transpileModule('const api = '+obj,{compilerOptions:{target:ts.ScriptTarget.ES2022,moduleDetection:ts.ModuleDetectionKind.Legacy,alwaysStrict:false}}).outputText.trim();
  return ['// Generated from the pinned isolated welcome preload.', '(function (token, origin, locale, windows) {',
    "  if (window.top !== window || location.origin !== origin || location.pathname !== "+JSON.stringify('/'+f.asset)+" || location.search || location.hash) return;",
    '  Object.freeze(locale.messages);',
    '  const resolveDesktopLocale = () => locale;',
    '  const WELCOME_IPC = '+JSON.stringify(f.api)+';',
    '  const listeners = new Set();',
    '  const invoke = window.__TAURI_INTERNALS__.invoke.bind(window.__TAURI_INTERNALS__);',
    '  const call = async (channel, ...args) => {',
    '    const result = await invoke("welcome_action",{token,channel,args});',
    '    if (result === null && [WELCOME_IPC.takeNotice,WELCOME_IPC.skip,WELCOME_IPC.copyLink].includes(channel)) return undefined;',
    '    return result;',
    '  };',
    '  const ipcRenderer = {invoke:call, on:(_channel, fn) => listeners.add(fn), removeListener:(_channel, fn) => listeners.delete(fn)};',
    '  Object.defineProperty(window,WELCOME_IPC.state, {value: value => { for (const fn of [...listeners]) fn(undefined, value); }});',
    def,'  Object.defineProperty(window,"dshWelcome",{value:Object.freeze(api)});',
    '  if (windows) document.addEventListener("DOMContentLoaded", () => {',
    '    const chrome = document.createElement("div"); chrome.className = "native-welcome-caption";',
    '    for (const [action, label] of [["minimize","Minimize"],["maximize","Maximize"],["close",locale.messages.closePage]]) {',
    '      const button = document.createElement("button"); button.type = "button"; button.className = "caption-"+action;',
    '      button.setAttribute("aria-label", label); button.disabled = action === "maximize";',
    '      button.addEventListener("click", () => void call("window-"+action).catch(()=>{})); chrome.append(button);',
    '    }',
    '    document.body.append(chrome);',
    '    document.addEventListener("pointerdown", event => { if (event.isTrusted && event.button === 0 && event.target instanceof Element && event.target.closest(".titlebar")) void call("window-drag").catch(()=>{}); });',
    '  }, {once:true});','})',''].join('\n');
}
