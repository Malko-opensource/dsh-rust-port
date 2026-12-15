import { randomUUID } from 'node:crypto';
import { EventEmitter } from 'node:events';
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import { runInNewContext } from 'node:vm';
import ts from 'typescript';
import { DESKTOP_IPC } from '../app/src/browser-ipc.js';

function original(name, electron) {
  const path = '../upstream/adapters/apps/desktop/src/' + name + '.ts';
  const js = ts.transpileModule(readFileSync(new URL(path, import.meta.url), 'utf8'), {
    compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS }
  }).outputText;
  const exports = {};
  const dependencies = new Map([['electron', electron], ['node:crypto', {randomUUID}], ['./ipc.ts', {DESKTOP_IPC}]]);
  runInNewContext(js, {exports, require(name) {
    if (!dependencies.has(name)) throw Error('Unknown desktop fixture import: ' + name);
    return dependencies.get(name);
  }, console, URL}, {filename: path});
  return exports;
}

export function originalBrowserBridge(transport) {
  return original('preload-browser', {ipcRenderer: transport}).createDesktopBrowserBridge();
}

async function reservations() {
  const noop = () => {};
  const session = {fromPartition() {
    return {setPermissionRequestHandler: noop, setPermissionCheckHandler: noop, setDevicePermissionHandler: noop,
      setDisplayMediaRequestHandler: noop, on: noop, webRequest: {onBeforeRequest: noop}};
  }};
  const {DesktopBrowserGuests} = original('browser-guests', {session});
  const owners = [new EventEmitter(), new EventEmitter()];
  let guests;
  function restart() {
    guests = new DesktopBrowserGuests(() => undefined);
    for (const owner of owners) {
      owner.removeAllListeners();
      guests.bind({webContents: owner}, noop);
    }
  }
  restart();
  const A = [97, 0xd800], B = [97, 0xfffd];
  const operations = [
    ['acquire', 0, A], ['acquire', 0, A], ['acquire', 1, B],
    ['release', 1, 0], ['release', 0, 0], ['release', 0, 0], ['cleanup', 0],
    ['release', 0, 1], ['release', 0, 2], ['acquire', 0, A], ['acquire', 0, B],
    ['acquire', 0, []], ['acquire', 0, null], ['acquire', 0, Array(4096).fill(65)],
    ['acquire', 0, Array(4097).fill(65)], ['restart'], ['acquire', 0, A],
    ['acquire', 1, A], ['inPage', 0], ['release', 1, 6],
    ['subframe', 0], ['release', 1, 6], ['rendererGone', 0], ['release', 1, 6],
    ['release', 0, 7], ['destroyed', 1], ['release', 0, 7], ['acquire', 0, A]
  ];
  const leases = [], partitions = [], expected = [];
  for (const [action, owner, value] of operations) {
    try {
      if (action === 'acquire') {
        const result = guests.acquire(owners[owner], value === null ? null : String.fromCharCode(...value));
        if (!partitions.includes(result.partition)) partitions.push(result.partition);
        if (leases.includes(result.lease)) throw Error('duplicate reservation');
        leases.push(result.lease);
        expected.push({partition: partitions.indexOf(result.partition)});
      } else {
        if (action === 'release') await guests.release(owners[owner], leases[value]);
        if (['cleanup','inPage','subframe'].includes(action))
          owners[owner].emit('did-start-navigation', {}, 'about:blank', action==='inPage', action!=='subframe');
        if (action === 'rendererGone') owners[owner].emit('render-process-gone');
        if (action === 'destroyed') owners[owner].emit('destroyed');
        if (action === 'restart') restart();
        expected.push(null);
      }
    } catch (error) { expected.push({error: error.message}); }
  }
  return {operations, expected};
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  if (process.platform !== 'win32') throw Error('The product comparison runs on Windows');
  process.stdout.write(JSON.stringify(await reservations()));
}


// Drive the pinned main-process popup handler without creating a network page.
// Only request URL and lease are observable at the preload boundary.
export function originalPopupGuest(onRequest) {
  const noop = () => {};
  const session = {fromPartition: () => ({setPermissionRequestHandler:noop,
    setPermissionCheckHandler:noop,setDevicePermissionHandler:noop,setDisplayMediaRequestHandler:noop,
    on:noop,webRequest:{onBeforeRequest:noop}})};
  const {DesktopBrowserGuests} = original('browser-guests', {session,app:{isPackaged:true}});
  const originalRegistry = new DesktopBrowserGuests(() => 'http://localhost:4518');
  const owner = Object.assign(new EventEmitter(), {isDestroyed:()=>false, send:onRequest});
  originalRegistry.bind({webContents:owner}, () => noop);
  const reservation = originalRegistry.acquire(owner, 'cwd:workspace');
  let route;
  const guest = Object.assign(new EventEmitter(), {
    setWindowOpenHandler: fn => { route=fn; },
    getURL: () => 'about:blank#'+reservation.lease,
    isDestroyed: () => false, close() { this.emit('destroyed'); }
  });
  owner.emit('will-attach-webview', {preventDefault(){throw Error('fixture declined');}}, {},
    {src:guest.getURL(),partition:reservation.partition});
  owner.emit('did-attach-webview', {}, guest);
  return {lease:reservation.lease, ready:()=>guest.emit('dom-ready'),
    request:(url,postBody)=>route({url,postBody}).action,
    release:()=>originalRegistry.release(owner,reservation.lease)};
}
