import {ORIGINAL_REPO} from './sibling-repos.mjs';
import assert from 'node:assert/strict';
import test from 'node:test';
import {existsSync,readFileSync} from 'node:fs';
import {join,dirname} from 'node:path';
import {fileURLToPath} from 'node:url';
import {ROUTES,OBLIGATIONS,buildContract,contractTarget,extractOriginal,originalSources,portIndex,portStatus,serialize} from './desktop-ipc-contract.mjs';

const root=join(dirname(fileURLToPath(import.meta.url)),'..');
const original=process.env.DSH_ORIGINAL_REPO??ORIGINAL_REPO;
const committed=()=>JSON.parse(readFileSync(join(root,contractTarget),'utf8'));
const synthetic=new Map([
  ['apps/desktop/src/ipc.ts',`export const DESKTOP_IPC = {save: 'x:save', tick: 'x:tick', ping: 'x:ping'} as const`],
  ['apps/desktop/src/main.ts',`import {ipcMain} from 'electron'
    import {DESKTOP_IPC} from './ipc.ts'
    if (process.platform === 'win32') {
      ipcMain.handle(DESKTOP_IPC.save, async (event, name: unknown): Promise<string> => {
        assertProductSender(event)
        if (typeof name !== 'string') throw new Error('bad name')
        return name
      })
    }
    ipcMain.on(DESKTOP_IPC.ping, (event, value: unknown) => { if (event.sender !== owner) return })
    window.webContents.send(DESKTOP_IPC.tick, 1)
    ipcMain.removeHandler(DESKTOP_IPC.save)`],
  ['apps/desktop/src/preload-app.ts',`import {contextBridge, ipcRenderer} from 'electron'
    import {DESKTOP_IPC} from './ipc.ts'
    contextBridge.exposeInMainWorld('api', {save: (n: string) => ipcRenderer.invoke(DESKTOP_IPC.save, n),
      tick: (f: () => void) => ipcRenderer.on(DESKTOP_IPC.tick, f), ping: () => ipcRenderer.send(DESKTOP_IPC.ping, 1)})`],
]);

test('reads channels, handlers, guards and preload exposure from the TypeScript AST',()=>{
  const {channels,diagnostics}=extractOriginal(synthetic);
  assert.deepEqual(diagnostics,[]);
  const save=channels.find(c=>c.channel==='x:save');
  assert.equal(save.direction,'invoke');
  const [handler]=save.handlers;
  assert.equal(handler.platform,"process.platform === 'win32'");
  assert.deepEqual(handler.senderChecks,['assertProductSender(event)']);
  assert.deepEqual(handler.validation,["typeof name !== 'string'"]);
  assert.deepEqual(handler.errors,['bad name']);
  assert.equal(handler.reply,'Promise<string>');
  assert.equal(save.renderer[0].exposes,'api.save');
  assert.equal(channels.find(c=>c.channel==='x:tick').direction,'event');
  const ping=channels.find(c=>c.channel==='x:ping');
  assert.equal(ping.direction,'send');
  assert.match(ping.handlers[0].senderChecks[0],/^inline: event\.sender !== owner/);
});

test('a reviewed command route needs a registered, manifested, granted and called Tauri command',()=>{
  const files={
    'desktop/src/a.rs':'#[tauri::command]\npub(crate) async fn do_it(webview: Webview) -> Result<(), String> { Ok(()) }',
    'desktop/src/main.rs':'tauri::generate_handler![a::do_it]',
    'desktop/build.rs':'tauri_build::AppManifest::new().commands(&["do_it"])',
    'desktop/tauri.conf.json':JSON.stringify({app:{security:{capabilities:[{identifier:'w',permissions:['allow-do-it']}]}}}),
    'app/src/x.js':"invoke('do_it')",
  };
  const index=portIndex(p=>files[p],Object.keys(files));
  const route={kind:'command',command:'do_it',bridge:['app/src/x.js']};
  assert.equal(portStatus(route,index).status,'implemented');
  for(const [file,broken] of [['desktop/src/main.rs','generate_handler![]'],['desktop/build.rs',''],['app/src/x.js','']]){
    const changed=portIndex(p=>p===file?broken:files[p],Object.keys(files));
    assert.equal(portStatus(route,changed).status,'broken',file);
  }
  assert.equal(portStatus(undefined,index).status,'missing');
});

test('the committed table is current for the pinned original and the port',{skip:!existsSync(original)&&'original repository unavailable'},()=>{
  const sources=originalSources(original);
  const contract=buildContract({original:extractOriginal(sources),mainText:sources.get('apps/desktop/src/main.ts')});
  assert.deepEqual(contract.diagnostics,[]);
  assert.deepEqual(contract.unroutedRoutes,[]);
  assert.equal(contract.channels.filter(c=>c.group==='DESKTOP_IPC').length,37);
  for(const o of contract.obligations)assert.ok(o.anchors.every(a=>a.present),`${o.id} anchors moved in main.ts`);
  assert.equal(serialize(contract),readFileSync(join(root,contractTarget),'utf8'),'run node tools/desktop-ipc-contract.mjs <original repo>');
});

test('every routed implementation still holds in the current port sources',()=>{
  const index=portIndex();
  const broken=committed().channels.map(c=>[c.channel,portStatus(ROUTES[c.channel],index)]).filter(([,s])=>s.status==='broken');
  assert.deepEqual(broken,[]);
});

test('checklist: every original IPC channel has a complete port implementation',()=>{
  const index=portIndex();
  const open=committed().channels.map(c=>[c.channel,portStatus(ROUTES[c.channel],index).status])
    .filter(([,status])=>status!=='implemented'&&status!=='replaced').map(([c,status])=>`${c} (${status})`);
  assert.deepEqual(open,[],`unported or partial channels: ${open.join(', ')}`);
});

test('checklist: main.ts remaining scope is wired into product callers',()=>{
  const pending=committed().obligations.flatMap(o=>o.parts.filter(p=>p.status!=='done').map(p=>`${o.id}: ${p.part}`));
  assert.equal(OBLIGATIONS.length,4);
  assert.deepEqual(pending,[],`pending main.ts scope:\n${pending.join('\n')}`);
});
