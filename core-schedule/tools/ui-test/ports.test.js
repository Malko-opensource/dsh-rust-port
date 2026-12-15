import { afterEach, beforeAll, describe, expect, it } from 'vitest';
import { createRawSnippet } from 'svelte';
import React, { act } from 'react';
import { createRoot } from 'react-dom/client';
import NativeFlow from '../../app/src/NativeDirectoryFlow.svelte';
import { NativeDirectoryFlow } from '../../upstream/adapters/packages/client/ui-directory-picker-native/src/client/flow.ts';
import manifest from '../../upstream/translated.json';
import { mountComponent } from './mount.svelte.js';
import { svgComponent } from '../svg-component.mjs';
import {projectionIdNormalizer} from '../tsx-projections-id-dom.mjs';
import {projectedSlotFixture} from './tsx-projections-slot-fixture.js';
import { projectionCases } from './generated-projection-cases.mjs';

const originals = import.meta.glob('../../upstream/translated/*.tsx', { eager: true });
const generated = import.meta.glob('../../app/src/translated/*/*.svelte', { eager: true });
const cleanups = [];
beforeAll(() => { globalThis.IS_REACT_ACT_ENVIRONMENT = true; });
afterEach(async () => {
  while (cleanups.length) await cleanups.pop()();
  localStorage.removeItem('dsh.workspace.view.v5');
  document.body.replaceChildren();
});

function sessionSnapshot(workspaceId, items, pinnedSessionIds = [], archivedSessionIds = []) {
  return {items, pinnedSessionIds, archivedSessionIds,
    workspaces: [{workspaceId, sessionIds: items.map(row => row.sessionId)}],
    orderSummaries: items.map(({sessionId, updatedAt, blank, origin, parentSessionId}) =>
      ({id:sessionId, updatedAt, blank, origin, parentId:parentSessionId}))};
}

function fixture(framework, Component, props, context) {
  const target = document.createElement('div');
  document.body.append(target);
  let app;
  if (framework === 'Svelte') {
    app = mountComponent(Component, target, props, context);
  } else {
    const root = createRoot(target);
    let current = props;
    app = {
      update(next) { current = { ...current, ...next }; act(() => root.render(React.createElement(Component, current))); },
      destroy() { act(() => root.unmount()); }
    };
    app.update({});
  }
  let disposed = false;
  const dispose = async () => {
    if (!disposed) { disposed = true; await app.destroy(); }
  };
  cleanups.push(dispose);
  return { target, update: app.update, dispose };
}

for (const [framework, Component] of [['React', NativeDirectoryFlow], ['Svelte', NativeFlow]]) {
  describe(framework + ' native directory flow', () => {
    it('opens once per rising edge, reports through current handlers and re-arms after cancellation', async () => {
      const calls = [], outcomes = [];
      function pick() {
        return new Promise((resolve, reject) => calls.push({ resolve, reject }));
      }
      const app = fixture(framework, Component, {
        open: false, pick, onCancel: () => outcomes.push('cancel'),
        onPicked: () => outcomes.push('old'), onError: message => outcomes.push(message)
      });
      expect(calls).toHaveLength(0);
      app.update({ open: true });
      app.update({ open: true, pick: () => pick(), onPicked: path => outcomes.push(path) });
      expect(calls).toHaveLength(1);
      calls[0].resolve('C:\\한글'); await Promise.resolve();
      app.update({ open: false }); app.update({ open: true });
      calls[1].resolve(null); await Promise.resolve();
      app.update({ open: false }); app.update({ open: true });
      calls[2].reject(new Error('picker unavailable')); await Promise.resolve();
      expect(outcomes).toEqual(['C:\\한글', 'cancel', 'picker unavailable']);
    });
    it('discards a settlement after unmount', async () => {
      let settle;
      const outcomes = [];
      const app = fixture(framework, Component, { open: true, pick: () => new Promise(r => { settle = r; }),
        onPicked: path => outcomes.push(path), onCancel: () => outcomes.push('cancel'), onError: e => outcomes.push(e) });
      await app.dispose(); settle('late'); await Promise.resolve();
      expect(outcomes).toEqual([]);
    });
  });
}

function svgTree(el) {
  return {
    tag: el.localName, namespace: el.namespaceURI,
    attrs: Object.fromEntries([...el.attributes].map(a => [a.name, a.value])),
    text: [...el.childNodes].filter(n => n.nodeType === 3 && n.textContent.trim()).map(n => n.textContent),
    children: [...el.children].map(svgTree)
  };
}
for (const entry of manifest.svelte) {
  it('matches the rendered source SVG: ' + entry.path, () => {
    const name = entry.target.split('/').pop().replace('.svelte', '');
    const original = fixture('React', originals['../../' + entry.source][name], {});
    const target = fixture('Svelte', generated['../../' + entry.target].default, {});
    for (const props of [{}, { size: 24, className: 'selected' }, { size: 0, className: undefined }]) {
      original.update(props); target.update(props);
      expect(svgTree(target.target.firstElementChild)).toEqual(svgTree(original.target.firstElementChild));
    }
  });
}

for (const entry of projectionCases) for (const name of entry.names) {
  it('matches the complete module on mount and prop updates '+entry.path+' '+name,async()=>{
    const [first,...updates]=entry.props[name];
    const reactSeat=projectedSlotFixture('React',first),svelteSeat=projectedSlotFixture('Svelte',first);
    const original=fixture('React',entry.original[name],reactSeat?.props(first)??first);
    const converted=fixture('Svelte',entry.converted[name],svelteSeat?.props(first)??first,svelteSeat?.context);
    const patterns=[...manifest.uiProjections,...manifest.supplementalUi].find(r=>r.path===entry.path)?.components.find(c=>c.name===name)?.opaqueIds;
    const sourceIds=projectionIdNormalizer('React',patterns),portIds=projectionIdNormalizer('Svelte',patterns);
    function compare(){
      expect([...portIds(converted.target).children].map(svgTree)).toEqual([...sourceIds(original.target).children].map(svgTree));
      expect(converted.target.textContent).toBe(original.target.textContent);
    }
    compare();
    for(const props of updates){
      original.update(reactSeat?.props(props)??props);
      converted.update(svelteSeat?.props(props)??props);
      compare();
    }
    if(svelteSeat){
      await converted.dispose();await original.dispose();
      await expect.poll(()=>svelteSeat.listeners.size).toBe(0);
    }
  });
}

const sourceLeaves = import.meta.glob('../../upstream/presentation/**/*.tsx', {eager:true});
const nativeLeaves = import.meta.glob('../../app/src/ported/**/*.svelte', {eager:true});

function exampleProps(entry, framework, round, clicks) {
  function value(type, key) {
    if (type?.fields) return Object.fromEntries(Object.entries(type.fields).map(([k,t]) => [k,value(t,k)]));
    if (type?.args) return (...args) => {
      if (type.returns==='void') { clicks.push(key); return; }
      if (type.returns==='string') return key+' '+args.join(',')+' '+round;
      return value(type.returns,key);
    };
    if (type==='boolean') return round!==0;
    if (type==='number') return round===0 ? 0 : 3;
    if (type==='snippet') return framework==='React' ? React.createElement('em',null,'child '+round) :
      createRawSnippet(() => ({render:()=>'<em>child '+round+'</em>'}));
    if (key==='colorScheme') return round===0?'light':'dark';
    if (key==='src' || key==='darkSrc') return './'+key+round+'.png';
    if (type==='string?') return round===0 ? undefined : key;
    return key+round;
  }
  return Object.fromEntries(Object.entries(entry.props).map(([key,type]) => [key,value(type,key)]));
}

for (const entry of manifest.presentations) {
  it('maps native HTML, callback and props on update: '+entry.path, () => {
    const reactClicks=[], svelteClicks=[];
    const original=fixture('React',sourceLeaves['../../'+entry.source][entry.name],exampleProps(entry,'React',0,reactClicks));
    const port=fixture('Svelte',nativeLeaves['../../'+entry.target].default,exampleProps(entry,'Svelte',0,svelteClicks));
    for (const round of [0,1,2]) {
      original.update(exampleProps(entry,'React',round,reactClicks));
      port.update(exampleProps(entry,'Svelte',round,svelteClicks));
      expect(svgTree(port.target.firstElementChild)).toEqual(svgTree(original.target.firstElementChild));
      for (const target of [original.target,port.target]) target.querySelector('button')?.click();
      expect(svelteClicks).toEqual(reactClicks);
    }
  });
}

it('holds components that require events, executable imports, or non-SVG elements for a dedicated rule', () => {
  for (const source of [
    'export function A(){return <svg onClick={run}/>} ',
    'import "./init"; export function A(){return <svg/>}',
    'export function A(){return <svg><foreignObject/></svg>}'
  ]) expect(() => svgComponent('case.tsx', source)).toThrow();
});

it('runs the workspace folder flow through the desktop IPC contract, including error and retry', async () => {
  const { mockIPC, clearMocks } = await import('@tauri-apps/api/mocks');
  const { default: Picker } = await import('../../app/src/WorkspacePicker.svelte');
  const { tick } = await import('svelte');
  const path = 'C:\\default-workspace';
  const units = text => Array.from({ length: text.length }, (_, i) => text.charCodeAt(i));
  const responses = [null, new Error('chooser unavailable'), units(path)];
  const commands = [];
  mockIPC((command, args) => {
    commands.push(command);
    if (command === 'pick_directory') {
      const result = responses.shift();
      if (result instanceof Error) throw result;
      return result;
    }
    if (command === 'unfollow_workspaces') return null;
    if (command === 'follow_workspaces') return JSON.stringify({type:'baseline',value:{items:[],archivedSessionIds:[],pinnedSessionIds:[]}});
    if (command === 'list_workspace_sessions') {
      expect(args.workspaceId).toBe('registered');
      return JSON.stringify(sessionSnapshot('registered', []));
    }
    if (command === 'create_workspace') {
      expect(JSON.parse(args.request)).toEqual({ path });
      return JSON.stringify({ created: true, workspace: { workspaceId: 'registered', path, title: 'default-workspace' } });
    }
    throw new Error('unexpected command ' + command);
  });
  cleanups.push(clearMocks);
  const { target } = fixture('Svelte', Picker, {});
  const firstButton = () => target.querySelector('button');
  await expect.poll(() => firstButton().disabled).toBe(false);
  firstButton().click();
  await expect.poll(() => commands.length).toBe(2);
  await expect.poll(() => firstButton().disabled).toBe(false);
  firstButton().click();
  await expect.poll(() => document.querySelector('[role=alert]')?.textContent).toContain('chooser unavailable');
  [...document.querySelectorAll('[role=dialog] button')].find(b => b.textContent.trim() === 'Choose again').click();
  await expect.poll(() => target.textContent).toContain(path);
  await tick();
  expect(target.textContent).toContain('Default workspace');
  await expect.poll(() => target.textContent).toContain('No sessions yet');
  expect(commands).toEqual(['follow_workspaces', 'pick_directory', 'pick_directory', 'pick_directory', 'create_workspace', 'list_workspace_sessions']);
});

it('preserves every factory icon export and the compact glyph switch', async () => {
  const original = await import('../../upstream/adapters/packages/client/ui-primitives/src/client/icons/index.tsx');
  const port = await import('../../app/src/ported/packages/client/ui-primitives/src/client/icons/index.ts');
  const [entry] = manifest.iconModules;
  expect(Object.keys(original).sort()).toEqual(Object.keys(port).sort());
  for (const {name, compact} of entry.components) {
    const react = fixture('React', original[name], {});
    const svelte = fixture('Svelte', port[name], {});
    for (const props of [{}, { size: 0, className: 'zero' }, { size: 19, ...(compact && {compact: true}) }]) {
      react.update(props); svelte.update(props);
      expect(svgTree(svelte.target.firstElementChild)).toEqual(svgTree(react.target.firstElementChild));
    }
    await react.dispose(); await svelte.dispose();
  }
}, 60000);

it('shows cold sessions for the selected workspace and pins the exact UTF-16 session id', async () => {
  const {mockIPC, clearMocks} = await import('@tauri-apps/api/mocks');
  const {default: Picker} = await import('../../app/src/WorkspacePicker.svelte');
  const {tick} = await import('svelte');
  const first = {workspaceId:'a',title:'First',path:'C:/one'};
  const other = {workspaceId:'b',title:'Second',path:'C:/two'};
  const row = (sessionId, title, updatedAt, extra = {}) => ({
    sessionId, updatedAt, blank:false, projections:{kind:"cached",asOfSeq:-1,values:{title}}, ...extra
  });
  const history = [row('new','Newer',9), row('\uD800',' Older ',2), row('hidden','Archived item',8),
    row('side','Side item',11,{origin:'side'}), row('blank','Blank item',12,{blank:true})];
  let finishFirst, feed;
  let pinned = [];
  mockIPC((command,args) => {
    if (command === 'unfollow_workspaces') return null;
    if (command === 'follow_workspaces') {
      feed = args.frames;
      return JSON.stringify({type:'baseline',value:{items:[first,other],archivedSessionIds:['hidden'],pinnedSessionIds:[]}});
    }
    if (command === 'set_session_pin') {
      expect(args.sessionId).toEqual([0xd800]); pinned = args.pinned ? ['\uD800'] : [];
      feed.onmessage(JSON.stringify({type:'pinned',pinnedSessionIds:pinned})); return JSON.stringify({pinnedSessionIds:pinned});
    }
    if (command === 'list_workspace_sessions') {
      if (args.workspaceId==='a') return new Promise(resolve => {finishFirst=resolve;});
      return JSON.stringify(sessionSnapshot('b',history,pinned,['hidden']));
    }
    throw Error(command);
  });
  cleanups.push(clearMocks);
  const {target}=fixture('Svelte',Picker,{locale:'en'});
  const button = text => [...target.querySelectorAll('button')].find(b=>b.textContent.trim()===text);
  await expect.poll(()=>Boolean(button('First'))).toBe(true);
  button('First').click();
  await expect.poll(()=>typeof finishFirst).toBe('function');
  button('Second').click();
  const section = () => target.querySelector('section[aria-label="Sessions"]');
  const titles = () => [...section().querySelectorAll('li > :first-child')].map(e=>e.textContent.trim());
  await expect.poll(titles).toEqual(['Newer','Older']);
  finishFirst(JSON.stringify(sessionSnapshot('a',[row('late','Stale result',20)])));
  await tick(); expect(titles()).toEqual(['Newer','Older']);
  section().querySelectorAll('li')[1].querySelector('button:last-child').click();
  await expect.poll(titles).toEqual(['Older','Newer']);
  const select = section().querySelector('select'); select.value='only'; select.dispatchEvent(new Event('change'));
  await expect.poll(titles).toEqual(['Archived item']);
  expect(section().querySelector('li button')).toBeNull();
});

it('paginates one passive observation and releases it when the transcript closes', async () => {
  const { mockIPC, clearMocks } = await import('@tauri-apps/api/mocks');
  const { default: Transcript } = await import('../../app/src/SessionTranscript.svelte');
  const closed = [], pages = [];
  const entry = (seq,text,extra={}) => ({type:'event',event:{type:'user/message',seq,surfaceOp:'append',
    data:{id:'message-'+seq,source:{kind:'user'},content:[{type:'text',text}]},...extra}});
  mockIPC((name,args) => {
    if(name==='open_session_history'){expect(args.sessionId).toEqual([0xd800]);return 17;}
    if(name==='close_session_history'){closed.push(args.lease);return;}
    if(name==='session_turn_outline') return '[]';
    if(name==='session_history_page'){
      expect(args.lease).toBe(17);
      pages.push(args.request);
      return JSON.stringify(pages.length===1 ? {cursor:8,records:[entry(8,'Newest')],hasMore:true} :
        {cursor:8,records:[entry(1,'<script>old</script>'),entry(2,'Hidden copy',{surfaceOp:{op:'replace'}})],hasMore:false});
    }
    throw Error(name);
  });
  cleanups.push(clearMocks);
  const app=fixture('Svelte',Transcript,{workspaceId:'w',sessionId:'\ud800',title:'History',language:'en',
    base:{close:'Close',retry:'Retry'},onClose(){}});
  await expect.poll(()=>app.target.textContent).toContain('Newest');
  [...app.target.querySelectorAll('button')].find(b=>b.textContent==='Load earlier').click();
  await expect.poll(()=>app.target.textContent).toContain('Start of conversation');
  expect(pages).toEqual([{maxMessages:500,turnWindow:{minMessages:50,minTurns:2}},
    {maxMessages:500,turnWindow:{minMessages:50,minTurns:2},beforeSeq:8,throughSeq:8}]);
  expect([...app.target.querySelectorAll('article')].map(n=>n.textContent.trim())).toEqual(['<script>old</script>','Newest']);
  expect(app.target.querySelector('script')).toBeNull();
  await app.dispose();
  await expect.poll(()=>closed).toEqual([17]);
});

it('uses the whole-log outline to page through an unloaded turn on the original lease', async () => {
  const {mockIPC, clearMocks} = await import('@tauri-apps/api/mocks');
  const {default: Transcript} = await import('../../app/src/SessionTranscript.svelte');
  const entry = (seq, text) => ({type:'event',event:{type:'user/message',seq,surfaceOp:'append',
    data:{id:'message-'+seq,source:{kind:'user'},content:[{type:'text',text}]}}});
  const reads = [], peeks = [];
  mockIPC((name, args) => {
    if (name === 'open_session_history') return 11;
    if (name === 'close_session_history') return;
    if (name === 'session_turn_outline') {
      peeks.push(args.lease);
      return JSON.stringify([{turn:1,seq:0,prompt:'Earlier',response:'Answer'},{turn:2,seq:4,prompt:'',response:''}]);
    }
    if (name !== 'session_history_page') throw Error(name);
    reads.push(args);
    return JSON.stringify(args.request.beforeSeq === undefined ?
      {cursor:5,hasMore:true,records:[entry(5,'Later')]} :
      {cursor:5,hasMore:false,records:[{type:'event',event:{type:'turn/start',seq:0,data:{turn:1}}},entry(1,'Earlier')]});
  });
  cleanups.push(clearMocks);
  const app = fixture('Svelte',Transcript,{workspaceId:'w',sessionId:'s',title:'A',language:'en',base:{close:'Close',retry:'Retry'},onClose(){}});
  const mark = () => app.target.querySelector('[aria-label="Load and jump to turn 1"]');
  await expect.poll(() => Boolean(mark())).toBe(true);
  mark().focus();
  await expect.poll(() => app.target.querySelector('[role="tooltip"]')?.textContent).toContain('Answer');
  mark().click();
  await expect.poll(() => Boolean(app.target.querySelector('[aria-label="Jump to turn 1"]'))).toBe(true);
  expect(peeks).toEqual([11]);
  expect(reads.map(r => [r.lease,r.request.beforeSeq,r.request.throughSeq])).toEqual([[11,undefined,undefined],[11,5,5]]);
  expect([...app.target.querySelectorAll('article')].map(r => r.dataset.turn)).toEqual(['1','2']);
  await app.dispose();
});

it('closes a late history lease after switching away before the open completes', async () => {
  const {mockIPC,clearMocks}=await import('@tauri-apps/api/mocks');
  const {default: Transcript}=await import('../../app/src/SessionTranscript.svelte');
  let finish;
  const commands=[];
  mockIPC((name,args)=>{
    commands.push([name,args.lease]);
    if(name==='open_session_history') return new Promise(resolve=>{finish=resolve;});
    if(name!=='close_session_history') throw Error(name);
  });
  cleanups.push(clearMocks);
  const app=fixture('Svelte',Transcript,{workspaceId:'w',sessionId:'old',title:'Old',language:'en',
    base:{close:'Close',retry:'Retry'},onClose(){}});
  await expect.poll(()=>typeof finish).toBe('function');
  await app.dispose(); finish(21);
  await expect.poll(()=>commands).toEqual([['open_session_history',undefined],['close_session_history',21]]);
});

it('preserves file type resolution, every category glyph and per-instance paint references', async () => {
  const { FileTypeIcon: Original, fileExtension: extension, classifyFileType: classify } =
    await import('../../upstream/adapters/packages/client/ui-primitives/src/client/FileTypeIcon.tsx');
  const { default: Port } = await import('../../app/src/primitives/FileTypeIcon.svelte');
  const api = await import('../../app/src/ported/packages/client/ui-primitives/src/client/file-classification.js');
  const { CODE_FILE_TYPES } = await import('../../app/src/ported/packages/client/ui-primitives/src/client/code-file-types.ts');
  const paths = ['C:\\a.b\\notes.PDF', 'a/.env', '.gitignore', 'README', 'x.', 'constructor', '__proto__', 'main.dart'];
  for (const path of paths) {
    const context = { files: { 'app/pubspec.yaml': 'flutter:' } };
    expect(api.fileExtension(path)).toBe(extension(path));
    expect(api.classifyFileType(path, context)).toBe(classify(path, context));
  }
  const input = { kind: 'folder', className: 'file', size: 19 };
  const original = fixture('React', Original, input);
  const port = fixture('Svelte', Port, input);
  function normalized(host) {
    const svg = host.querySelector('svg').cloneNode(true);
    const ids = [...svg.querySelectorAll('[id]')].map(node => node.id);
    for (const node of [svg, ...svg.querySelectorAll('*')]) {
      for (const attr of [...node.attributes]) {
        let value = attr.value;
        for (const [index, id] of ids.entries()) value = value.replaceAll(id, 'same-' + index);
        if (attr.value !== value) node.setAttributeNS(attr.namespaceURI, attr.name, value);
      }
    }
    return svgTree(svg);
  }
  for (const kind of ['code','excel','folder','html','image','markdown','other','pdf','ppt','video','word', ...CODE_FILE_TYPES]) {
    original.update({ kind });
    port.update({ kind });
    expect(normalized(port.target), kind).toEqual(normalized(original.target));
  }
  const path = 'nested/GUIDE.MD';
  original.update({ path, size: 0 });
  port.update({ path, size: 0 });
  expect(normalized(port.target)).toEqual(normalized(original.target));
});

it('matches lazy JSON disclosure, UTF-16 truncation, prop changes and stringify fallback', async () => {
  const { JsonBlock: Original } = await import('../../upstream/adapters/packages/client/ui-primitives/src/client/markdown/JsonBlock.tsx');
  const { default: Port } = await import('../../app/src/primitives/JsonBlock.svelte');
  const props = { label: 'Extra', payload: 'a'.repeat(19998) + '🌱', truncatedLabel: n => 'cut ' + n };
  const original = fixture('React', Original, props), port = fixture('Svelte', Port, props);
  function compare() {
    expect(port.target.querySelector('button').textContent).toBe(original.target.querySelector('button').textContent);
    expect(port.target.querySelector('pre')?.textContent).toBe(original.target.querySelector('pre')?.textContent);
  }
  compare();
  original.update({ defaultOpen: true }); port.update({ defaultOpen: true }); compare();
  act(() => original.target.querySelector('button').click());
  port.target.querySelector('button').click();
  await expect.poll(() => !!port.target.querySelector('pre')).toBe(true);
  compare();
  for (const payload of [undefined, 4n, { nested: [1, '끝'] }]) {
    original.update({ payload }); port.update({ payload }); compare();
  }
});

it('renders persisted mixed user blocks in attachment order before one bubble', async () => {
  const { mockIPC, clearMocks } = await import('@tauri-apps/api/mocks');
  const { default: Transcript } = await import('../../app/src/SessionTranscript.svelte');
  const blocks = [
    {type:'text',text:'A'}, {type:'file',attachment:{name:'one.PDF',bytes:1536}},
    {type:'image',attachment:{name:'middle.png',attachmentId:'sha256:'+'a'.repeat(64),width:8,height:4,mediaType:'image/png',bytes:3}}, {type:'unknown',extra:'extra'},
    {type:'file',attachment:{name:'.log',bytes:1}}, {type:'text',text:'한글'}
  ];
  mockIPC(name => {
    if (name === 'open_session_history') return 11;
    if (name === 'session_turn_outline') return '[]';
    if (name === 'read_session_image') return Uint8Array.of(1, 2, 3).buffer;
    if (name === 'close_session_history') return;
    if (name !== 'session_history_page') throw Error(name);
    return JSON.stringify({ cursor:1, hasMore:false, records:[{event:{seq:1,type:'user/message',surfaceOp:'append',
      data:{id:'message-1',source:{kind:'user'},content:blocks}}}] });
  });
  cleanups.push(clearMocks);
  const port = fixture('Svelte', Transcript, {workspaceId:'w', sessionId:'s', title:'History', language:'en', base:{}, onClose(){}});
  await expect.poll(() => !!port.target.querySelector('[data-message-bubble]')).toBe(true);
  const row = port.target.querySelector('[data-message-attachments]');
  const bubble = port.target.querySelector('[data-message-bubble]');
  expect(row.nextElementSibling).toBe(bubble);
  await expect.poll(() => row.querySelector('img')?.alt).toBe('middle.png');
  expect([...row.children].map(n => n.getAttribute('title') ?? n.querySelector('img')?.alt)).toEqual(['one.PDF', 'middle.png', '.log']);
  const opener = row.querySelector('button[data-variant="tile"]');
  opener.focus(); opener.click();
  await expect.poll(() => document.querySelector('[role="dialog"] img')?.alt).toBe('middle.png');
  window.dispatchEvent(new KeyboardEvent('keydown', {key:'Escape', bubbles:true}));
  await expect.poll(() => document.querySelector('[role="dialog"]')).toBeNull();
  expect(document.activeElement).toBe(opener);
  expect(row.textContent).toContain('PDF 1.5KB');
  expect(row.textContent).toContain('LOG 1B');
  expect(bubble.querySelector('span').textContent).toBe('A한글');
  bubble.querySelector('button').click();
  await expect.poll(() => JSON.parse(bubble.querySelector('pre')?.textContent ?? 'null')).toEqual(blocks[3]);
});

it('reconstructs the original RemoteError on workspace rejection and preserves unrelated transport errors', async () => {
  const { mockIPC, clearMocks } = await import('@tauri-apps/api/mocks');
  const { renameWorkspace } = await import('../../app/src/desktop.js');
  const { RemoteError, remoteErrorOf } = await import('../../app/src/ported/packages/typert/protocol/src/remote-error.js');
  const { HarnessError } = await import('../../app/src/ported/packages/util/error/src/index.js');
  const wire = {code:'workspace/name-conflict',message:"Workspace name 'x' is already in use",details:{name:'x'}};
  let reason = JSON.stringify(wire);
  mockIPC(() => Promise.reject(reason)); cleanups.push(clearMocks);
  const rejected = await renameWorkspace('id','x').then(() => null, error => error);
  expect(rejected).toBeInstanceOf(RemoteError);
  expect(rejected).toBeInstanceOf(HarnessError);
  expect(rejected).toBeInstanceOf(Error);
  expect(remoteErrorOf(rejected)).toBe(rejected);
  expect(rejected.details).toEqual(wire.details);
  expect(rejected.message).toBe(wire.message);
  expect(rejected.cause).toBeUndefined();
  reason = new Error('disconnected');
  await expect(renameWorkspace('id','x')).rejects.toBe(reason);
});

it('keeps a failed historical image read retryable at the session boundary', async () => {
  const { mockIPC, clearMocks } = await import('@tauri-apps/api/mocks');
  const { historicalImages } = await import('../../app/src/history-images.js');
  let reads = 0;
  const ref = { attachmentId:'sha256:'+'a'.repeat(64), mediaType:'image/png', bytes:2, width:2, height:1 };
  mockIPC((name,args) => {
    expect(name).toBe('read_session_image'); expect(args.lease).toBe(14); expect(args.attachment).toEqual(ref);
    if (++reads === 1) throw JSON.stringify({code:'session/attachment-invalid', message:'Attachment object is missing.', details:{reason:'ATTACHMENT_NOT_FOUND'}});
    return Uint8Array.of(1,2).buffer;
  });
  cleanups.push(clearMocks);
  const cache = historicalImages('s', () => 14);
  try {
    await expect(cache.load(ref)).rejects.toThrow('session/attachment-invalid: Attachment object is missing.');
    const second = cache.load(ref);
    expect(cache.load(ref)).toBe(second);
    const url = await second;
    expect(cache.load.peek(ref)).toBe(url);
    expect(reads).toBe(2);
  } finally { cache.dispose(); }
});

it('persists a browser drag against the complete account, keeps hidden slots and restores the v5 view', async () => {
  const {default: Sessions} = await import('../../app/src/WorkspaceSessions.svelte');
  const {createWorkspaceViewStore} = await import('../../app/src/ported/packages/client/ui-workspace/src/client/stores.js');
  const {en: words} = await import('../../app/src/ported/packages/client/ui-workspace/src/client/locales.ts');
  const {mockIPC,clearMocks} = await import('@tauri-apps/api/mocks');
  const names = ['pin','first','hidden','second','last'];
  const items = names.map((sessionId,i) => ({sessionId,updatedAt:10-i,blank:false,projections:{kind:"cached",asOfSeq:-1,values:{title:sessionId}}}));
  const snapshot = sessionSnapshot('w',items,['pin'],['hidden']);
  snapshot.workspaces.push({workspaceId:'other',sessionIds:['other-row']});
  snapshot.orderSummaries.push({id:'other-row',updatedAt:1,blank:false},{id:'loose',updatedAt:0,blank:false});
  mockIPC(name => { if (name === 'list_workspace_sessions') return JSON.stringify(snapshot); throw Error(name); });
  cleanups.push(clearMocks);
  const mount = () => fixture('Svelte',Sessions,{workspaceId:'w',workspaceView:createWorkspaceViewStore().create(),words,base:{retry:'Retry'},language:'en'});
  const app = mount();
  const titles = root => [...root.querySelectorAll('li')].map(row => row.firstElementChild.textContent.trim());
  await expect.poll(() => titles(app.target)).toEqual(['pin','first','second','last']);
  const row = name => [...app.target.querySelectorAll('li')].find(el => el.firstElementChild.textContent.trim() === name);
  const pin=()=>row('pin').querySelector('[role=img]');
  expect(pin()?.getAttribute('aria-label')).toBe(words['row.pinned']);
  expect(pin()?.title).toBe(words['row.pinned']);
  expect(pin()?.querySelector('svg')?.getAttribute('aria-hidden')).toBe('true');
  expect(row('first').querySelector('[role=img]')).toBeNull();
  const {ja}=await import('../../app/src/ported/packages/client/ui-workspace/src/client/locales.ts');
  app.update({words:ja});
  expect(pin()?.getAttribute('aria-label')).toBe(ja['row.pinned']);
  app.update({words});
  const transfer = {dropEffect:'none',setData() {}};
  function fire(name,type,y=0) {
    const event = new Event(type,{bubbles:true,cancelable:true});
    Object.defineProperties(event,{dataTransfer:{value:transfer},clientY:{value:y}});
    row(name).dispatchEvent(event);
  }
  fire('last','dragstart'); fire('pin','drop',-1); fire('last','dragend');
  expect(titles(app.target)).toEqual(['pin','first','second','last']);
  fire('last','dragstart'); fire('first','dragover',1); fire('first','drop',1); fire('last','dragend');
  await expect.poll(() => titles(app.target)).toEqual(['pin','first','last','second']);
  const persisted = JSON.parse(localStorage.getItem('dsh.workspace.view.v5'));
  expect(persisted.orderBy).toBe('manual');
  expect(persisted.sessionOrderByAccount.w).toEqual(['pin','first','last','hidden','second']);
  expect(persisted.sessionOrderByAccount.other).toEqual(['other-row']);
  expect(persisted.sessionOrderByAccount['']).toEqual(['loose']);
  const filter = app.target.querySelector('select'); filter.value='show'; filter.dispatchEvent(new Event('change'));
  await app.dispose();
  const restored=mount();
  await expect.poll(() => titles(restored.target)).toEqual(['pin','first','last','hidden','second']);
  const order=restored.target.querySelectorAll('select')[1]; order.value='updated';order.dispatchEvent(new Event('change'));
  await expect.poll(() => titles(restored.target)).toEqual(names);
  expect(JSON.parse(localStorage.getItem('dsh.workspace.view.v5')).sessionOrderByAccount).toEqual({});
});

it('preserves drag preview DOM, offsets, capture fallback, replacement and owner cleanup', async () => {
  const { useRowDragPreview } = await import('../../upstream/adapters/packages/client/ui-primitives/src/client/useRowDragPreview.ts');
  const { createRowDragPreview } = await import('../../app/src/ported/packages/client/ui-primitives/src/client/row-drag-preview.js');
  const row=document.createElement('li'); row.dataset.rowKey='session:s'; row.innerHTML='<button>session</button>';
  row.style.setProperty('--test-width','9px'); document.body.append(row);
  row.getBoundingClientRect=()=>({width:100,height:20,left:5,top:6});
  const props=['--test-width']; let original;
  function Hook() { original=useRowDragPreview('row-bg',props); return null; }
  const render=fixture('React',Hook,{});
  const native=createRowDragPreview('row-bg',props);
  const capture = api => {
    let img,offset; const event={currentTarget:row,clientX:13,clientY:10,dataTransfer:{setDragImage(el,x,y){img=el;offset=[x,y];}}};
    api.start(event); const first=img; api.start(event);
    expect(first.isConnected).toBe(false);
    const observed=[offset,img.className,img.inert,img.getAttribute('aria-hidden'),img.style.left,img.style.width,
      img.style.getPropertyValue('--test-width'),img.firstElementChild.hasAttribute('data-row-key'),img.querySelector('button').tabIndex];
    expect(api.clear()).toBe(true); expect(img.isConnected).toBe(false); expect(api.clear()).toBe(false);
    api.start({...event,dataTransfer:{setDragImage(){throw Error('unsupported')}}}); expect(api.clear()).toBe(true);
    api.start(event);return {observed,img};
  };
  const a=capture(original),b=capture(native.value); expect(b.observed).toEqual(a.observed);
  expect(a.observed[0]).toEqual([8,4]); expect(a.observed.slice(-2)).toEqual([false,-1]);
  await render.dispose(); native.dispose(); expect(a.img.isConnected||b.img.isConnected).toBe(false);
});

it('mounts ordered module metadata into the destination document and releases styles with the Svelte root', async () => {
  const { UiRenderer } = await import('../../app/src/renderer.js');
  const { RendererModules } = await import('../../app/src/renderer-modules.js');
  const { IconFolderCloseRegular } = await import('../../app/src/ported/packages/client/ui-primitives/src/client/icons/index.ts');
  const { DocumentStyles: Original } = await import('../../upstream/client/packages/client/ui-renderer/src/client/styles/document-styles.ts');
  const service = new RendererModules(), renderer = new UiRenderer(service);
  const originalDoc = document.implementation.createHTMLDocument('reference');
  const reference = new Original(originalDoc.head, service);
  const subject = document.createElement('div');
  document.body.appendChild(subject);
  const other = document.createElement('style');
  document.head.appendChild(other);
  const record = (owner,text,edges=[]) => ({id:owner,ownerId:owner,edges,isolation:{style:false},
    meta:()=>({stylesheets:{'src/one.css':{text:()=>text}}})});
  const styles = page => [...page.head.querySelectorAll('style[data-plugin]')].map(el=>[el.dataset.plugin,el.dataset.path,el.textContent]);
  const dropTheme = service.register(record('fixture-theme','.t{}'));
  const dropPanel = service.register(record('fixture-panel','.p{}',['fixture-theme/client']));
  const release = renderer.mount(subject,IconFolderCloseRegular);
  reference.mount();
  try {
    expect(styles(document)).toEqual(styles(originalDoc));
    expect(styles(document).map(s=>s[0])).toEqual(['fixture-theme','fixture-panel']);
    dropPanel();
    expect(styles(document)).toEqual(styles(originalDoc));
    dropTheme();
    const replacement = service.register(record('fixture-theme','.new{}'));
    release();
    expect(styles(document)).toEqual([]);
    expect(document.head.contains(other)).toBe(true);
    const close = renderer.mount(subject,IconFolderCloseRegular);
    release();
    expect(styles(document)).toEqual(styles(originalDoc));
    close(); replacement();
  } finally { renderer.dispose(); reference.dispose(); other.remove(); subject.remove(); }
});

it('the shell elects a live root and isolates a failed registration before falling back', async()=>{
  const { SlotCore } = await import('../../app/src/client-modules/packages/client/ui-slots/src/client/index.js');
  const { RootSlotRegistry } = await import('../../app/src/root-slot-registry.js');
  const { buildRenderApp } = await import('../../app/src/slot-assembly.js');
  const { default: RootOutlet } = await import('../../app/src/RootOutlet.svelte');
  const { IconFolderCloseRegular, IconPlusOutlineRegular } = await import('../../app/src/ported/packages/client/ui-primitives/src/client/icons/index.ts');
  const core=new SlotCore(), slots=new RootSlotRegistry(core);
  const build=buildRenderApp({ctx:{slots}});
  const render={renderRoot:(registry,owner)=>({component:RootOutlet,props:{registry,owner}})};
  expect(build).toThrow(/not installed/);
  const uninstall=slots.install(render);
  expect(()=>slots.install(render)).toThrow(/already installed/);
  expect(()=>slots.renderSlot('other',{})).toThrow(/only renders 'root'/);
  expect(build).toThrow(/no registration/);
  const first=core.register({name:'root',module:'first'},IconFolderCloseRegular);
  const root=build();
  const app=fixture('Svelte',root.component,root.props);
  const anchor=()=>app.target.querySelector('[data-slot="root"]');
  expect(anchor().dataset.plugin).toBe('first');
  const next=core.register({name:'root',priority:-1,module:'next'},IconPlusOutlineRegular);
  await expect.poll(()=>anchor()?.dataset.plugin).toBe('next');
  expect(()=>core.register({name:'root',priority:-1},IconFolderCloseRegular)).toThrow(/priority/);
  const reports=[];
  const stop=core.onEntryError((key,entry,error,info)=>reports.push([key,entry.module,error.message,info.abdicated]));
  const broken=core.register({name:'root',priority:-2,module:'broken'},()=>{throw Error('component failed');});
  await expect.poll(()=>reports).toEqual([['root','broken','component failed',true]]);
  await expect.poll(()=>anchor()?.dataset.plugin).toBe('next');
  next();await expect.poll(()=>anchor()?.dataset.plugin).toBe('first');
  first();await expect.poll(()=>!!app.target.querySelector('[data-slot-error="root"]')).toBe(true);
  await app.dispose();broken();stop();uninstall();expect(build).toThrow(/not installed/);
});


it('keeps an opened Session title across a stale list refresh and ignores a closed opening', async () => {
  const {default: Sessions} = await import('../../app/src/WorkspaceSessions.svelte');
  const {createWorkspaceViewStore} = await import('../../app/src/ported/packages/client/ui-workspace/src/client/stores.js');
  const {en: words} = await import('../../app/src/ported/packages/client/ui-workspace/src/client/locales.ts');
  const {mockIPC, clearMocks} = await import('@tauri-apps/api/mocks');
  let reads=0, finish;
  const row=id=>({sessionId:id,updatedAt:10,blank:false,
    projections:{kind:'cached',asOfSeq:1000,values:{title:'cached '+id}}});
  const page=title=>JSON.stringify({cursor:1,records:[],hasMore:false,
    projections:{asOfSeq:1,values:{title,sessionListMetadata:{blank:false,lastPromptAt:200}}}});
  mockIPC((name,args)=>{
    if (name==='list_workspace_sessions') { reads++; return JSON.stringify(sessionSnapshot('w',[row('a'),row('b')])); }
    if (name==='open_session_history') return args.sessionId[0];
    if (name==='session_history_page') return args.lease===97 ? page('from log') : new Promise(resolve=>{finish=resolve;});
    if (name==='set_session_pin') return '[]';
    if (name==='session_turn_outline') return '[]';
    if (name==='close_session_history') return;
    throw Error(name);
  });
  cleanups.push(clearMocks);
  const app=fixture('Svelte',Sessions,{workspaceId:'w',workspaceView:createWorkspaceViewStore().create(),
    words,language:'en',base:{close:'Close',retry:'Retry'}});
  const item = id=>app.target.querySelector('[data-row-key="session:'+id+'"]');
  await expect.poll(()=>item('a')?.firstElementChild.textContent).toBe('cached a');
  item('a').firstElementChild.click();
  await expect.poll(()=>app.target.querySelector('header h2')?.textContent).toBe('from log');
  expect(item('a').firstElementChild.textContent).toBe('from log');
  item('a').lastElementChild.click();
  await expect.poll(()=>reads).toBe(2);
  expect(item('a').firstElementChild.textContent).toBe('from log');
  item('b').firstElementChild.click();
  await expect.poll(()=>typeof finish).toBe('function');
  app.target.querySelector('header button').click();
  await expect.poll(()=>app.target.querySelector('header')).toBe(null);
  finish(page('late'));
  await new Promise(resolve=>setTimeout(resolve,0));
  expect(item('b').firstElementChild.textContent).toBe('cached b');
});

