// Parity: original experimental inspector bottom panel (React) vs the Svelte port in app/src/experimental/inspector.
// Both components are taken from their own registerInspectorPage through a fake context; replays the original
// bottom.client.spec.tsx open/collapse, pointer-resize and keyboard-resize cases (the shortcut runtime itself is not
// ported here: the toggle is driven through the registered shortcut's resolve()).
import {afterEach,expect,it,vi} from 'vitest';
import {both,click,keydown,observe,translator} from './experimental-ui-kit.js';
import {fakeContext} from './inspector-helpers.js';
import {registerInspectorPage as originalRegister} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/inspector/src/client/bottom/page.tsx';
import {en} from '../../../app/src/client-modules/packages/experimental/inspector/src/client/bottom/locales.js';
import {registerInspectorPage} from '../../../app/src/experimental/inspector/page.js';
import InspectorResizeHandle from '../../../app/src/experimental/inspector/InspectorResizeHandle.svelte';
import {InspectorResizeHandle as OriginalResizeHandle} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/inspector/src/client/bottom/resize.tsx';

const t=translator(en);
afterEach(()=>{document.body.replaceChildren();});

it('registerInspectorPage registers the same locale, shortcut and shell.bottom slot as the original',()=>{
  const expected=fakeContext(),actual=fakeContext();
  originalRegister(expected.ctx,'client-page');registerInspectorPage(actual.ctx,'client-page');
  expect(actual.calls).toEqual(expected.calls);
  const injected=actual.slot.options.inject(),reference=expected.slot.options.inject();
  expect(injected.frontendUrl).toBe('inspector/devtools/devtools_app.html?disableLocaleInfoBar=true&clientSourceId=client-page');
  expect(injected.frontendUrl).toBe(reference.frontendUrl);
  expect(Object.keys(injected).sort()).toEqual(Object.keys(reference).sort());
});

function pagePanel(register) {
  const f=fakeContext();register(f.ctx,'client-page');
  const injected=f.slot.options.inject();
  const toggle=target=>f.shortcuts[0].resolve({target}).run();
  return {component:f.slot.component,injected,toggle};
}
const pointer=(type,clientY,pointerId=1,button=0)=>async({query,dispatch})=>{
  dispatch(()=>query('[role="separator"]').dispatchEvent(new PointerEvent(type,{clientY,pointerId,button,bubbles:true})));
};

it('InspectorPage opens, retains the iframe while collapsed, closes and restores opener focus',async()=>{
  const original=pagePanel(originalRegister),port=pagePanel(registerInspectorPage);
  const binds=[];
  const props=(framework,log,React)=>{
    const {injected}=framework==='react'?original:port;
    return {t,frontendUrl:injected.frontendUrl,close:injected.close,usePanel:observe(injected.hooks.panel,framework,React),
      bindFrame:frame=>{log.push(['bind',frame.tagName]);return()=>log.push('release');}};
  };
  const opener=document.createElement('input');
  const toggle=async({framework,dispatch})=>dispatch(()=>(framework==='react'?original:port).toggle(opener));
  const [expected,actual]=await both(original.component,port.component,props,[
    ['open',toggle],['collapse',toggle],['reopen',toggle],
    ['close',click('button[aria-label="close"], button[aria-label="Collapse"]')],
    ['focus',async({log})=>log.push(document.activeElement===opener)],
  ]);
  expect(actual).toEqual(expected);
  expect(expected.find(s=>s.step==='open').root[0].children.at(-1).attributes.src).toContain('devtools_app.html');
});

it('InspectorResizeHandle bounds pointer and keyboard resizing like the original',async()=>{
  const props=(framework,log)=>{let height=45;const p={height,label:'Resize',panelId:'panel',onResize:v=>{log.push(v);}};return p;};
  let captured;
  const capture=async({query})=>{Object.assign(query('[role="separator"]'),{setPointerCapture:id=>{captured=id;},hasPointerCapture:id=>captured===id,releasePointerCapture:()=>{captured=undefined;}});};
  const [expected,actual]=await both(OriginalResizeHandle,InspectorResizeHandle,props,[
    ['capture',capture],['secondary',pointer('pointerdown',500,1,2)],['move',pointer('pointermove',400)],
    ['down',pointer('pointerdown',500)],['competing',pointer('pointerdown',200,2)],['other move',pointer('pointermove',0,2)],
    ['move',pointer('pointermove',500-window.innerHeight/10)],['up',pointer('pointerup',500-window.innerHeight/5)],
    ['after',pointer('pointermove',0)],['down',pointer('pointerdown',500)],['high',pointer('pointermove',-window.innerHeight)],
    ['low',pointer('pointermove',window.innerHeight*2)],['cancel',pointer('pointercancel',0)],['ignored',pointer('pointermove',0)],
    ['down',pointer('pointerdown',500)],['lost',pointer('lostpointercapture',500)],['ignored',pointer('pointermove',0)],
    ['rerender',async({update,dispatch})=>dispatch(()=>update({height:62.4}))],
    ['ArrowUp',keydown('[role="separator"]','ArrowUp')],['ArrowDown',keydown('[role="separator"]','ArrowDown')],
    ['Home',keydown('[role="separator"]','Home')],['End',keydown('[role="separator"]','End')],['a',keydown('[role="separator"]','a')],
  ]);
  expect(actual).toEqual(expected);
  expect(expected.at(-1).log).toEqual([55,65,80,20,67.4,57.4,20,80]);
});

it('InspectorPage resizes through its divider and keeps the height across collapse',async()=>{
  const original=pagePanel(originalRegister),port=pagePanel(registerInspectorPage);
  const props=(framework,log,React)=>{
    const {injected}=framework==='react'?original:port;
    return {t,frontendUrl:injected.frontendUrl,close:injected.close,usePanel:observe(injected.hooks.panel,framework,React),bindFrame:()=>()=>{}};
  };
  const toggle=async({framework,dispatch})=>dispatch(()=>(framework==='react'?original:port).toggle(document.body));
  const capture=async({query})=>{let c;Object.assign(query('[role="separator"]'),{setPointerCapture:id=>{c=id;},hasPointerCapture:id=>c===id,releasePointerCapture:()=>{c=undefined;}});};
  const [expected,actual]=await both(original.component,port.component,props,[
    ['open',toggle],['capture',capture],['down',pointer('pointerdown',500)],['move',pointer('pointermove',500-window.innerHeight/10)],
    ['up',pointer('pointerup',500-window.innerHeight/5)],['collapse',toggle],['reopen',toggle],
    ['End',keydown('[role="separator"]','End')],['Home',keydown('[role="separator"]','Home')],
  ]);
  expect(actual).toEqual(expected);
});

// --- register.js (client plugin.ts) ---
import * as originalPlugin from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/inspector/src/client/plugin.ts';
import * as plugin from '../../../app/src/experimental/inspector/register.js';

it('register.js keeps the plugin name, inject list, lifetime effect and bootstrap-failure warning',async()=>{
  expect(plugin.name).toBe(originalPlugin.name);
  expect(plugin.inject).toEqual(originalPlugin.inject);
  const run=async(module)=>{
    const calls=[];
    const ctx={effect:(fn,label)=>{calls.push(['effect',label]);},on:(name)=>{calls.push(['on',name]);},
      logger:{warn:(message,error)=>calls.push(['warn',message,String(error)]),error:(message)=>calls.push(['error',message])}};
    const fetch=vi.fn(async(route)=>{calls.push(['fetch',route]);return {ok:false,status:503};});
    vi.stubGlobal('fetch',fetch);
    try { await module.apply(ctx); } finally { vi.unstubAllGlobals(); }
    return calls;
  };
  const expected=await run(originalPlugin),actual=await run(plugin);
  expect(actual).toEqual(expected);
  expect(expected).toContainEqual(['warn','experimental-inspector: Client connection failed; reconnect or reload the page to retry','Error: Inspector bootstrap failed: HTTP 503']);
});

// --- bootstrap parser (shared/bridge/control-codec.ts parseInspectorClientBootstrap) and the transport seam ---
import {parseInspectorClientBootstrap as originalParse} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/inspector/src/shared/bridge/control-codec.ts';
import {parseInspectorClientBootstrap} from '../../../app/src/experimental/inspector/bootstrap-codec.js';

const validBootstrap=()=>({endpoint:'ws://127.0.0.1:9229/inspector',protocol:'dsh-inspector.v1',maxQueuedRecords:100,
  maxQueuedBytes:1_000_000,maxRecordsPerFrame:50,maxFrameBytes:65_536,reconnectBaseMs:100,reconnectMaxMs:5000,
  queryTimeoutMs:3000,maxRuntimeObjectsPerSession:1000,maxRuntimePropertiesPerResult:200,maxCordisNodes:500,
  maxClientSourceBytes:2_000_000});
const outcome=(parse,value)=>{try{return {ok:parse(value)};}catch(error){return {error:error instanceof Error?error.message:String(error)};}};
const bootstrapCases=[
  ['valid',validBootstrap()],
  ['valid with zero-free limits at 1',{...validBootstrap(),maxQueuedRecords:1,reconnectBaseMs:1,reconnectMaxMs:1}],
  ['not an object',null],['array',[]],['string','ws://127.0.0.1'],
  ['missing key',(({maxCordisNodes,...rest})=>rest)(validBootstrap())],
  ['extra key',{...validBootstrap(),extra:true}],
  ['endpoint not string',{...validBootstrap(),endpoint:1}],['protocol not string',{...validBootstrap(),protocol:null}],
  ['relative endpoint',{...validBootstrap(),endpoint:'/inspector'}],
  ['wss endpoint',{...validBootstrap(),endpoint:'wss://127.0.0.1:9229/'}],
  ['http endpoint',{...validBootstrap(),endpoint:'http://127.0.0.1:9229/'}],
  ['localhost name',{...validBootstrap(),endpoint:'ws://localhost:9229/'}],
  ['remote host',{...validBootstrap(),endpoint:'ws://10.0.0.1:9229/'}],
  ['ipv6 loopback',{...validBootstrap(),endpoint:'ws://[::1]:9229/'}],
  ['empty protocol',{...validBootstrap(),protocol:''}],
  ['valid protocol of 256 characters',{...validBootstrap(),protocol:'p'.repeat(256)}],['protocol 257',{...validBootstrap(),protocol:'p'.repeat(257)}],
  ...['maxQueuedRecords','maxQueuedBytes','maxRecordsPerFrame','maxFrameBytes','reconnectBaseMs','reconnectMaxMs','queryTimeoutMs',
    'maxRuntimeObjectsPerSession','maxRuntimePropertiesPerResult','maxClientSourceBytes','maxCordisNodes'].flatMap(key=>[
    [`${key} zero`,{...validBootstrap(),[key]:0}],[`${key} negative`,{...validBootstrap(),[key]:-1}],
    [`${key} fraction`,{...validBootstrap(),[key]:1.5}],[`${key} unsafe`,{...validBootstrap(),[key]:2**53}],
    [`${key} string`,{...validBootstrap(),[key]:'1'}]]),
  ['reconnectMax below base',{...validBootstrap(),reconnectBaseMs:500,reconnectMaxMs:499}],
];
for(const [label,value] of bootstrapCases) it(`parseInspectorClientBootstrap matches the original: ${label}`,()=>{
  const expected=outcome(originalParse,value),actual=outcome(parseInspectorClientBootstrap,value);
  expect(actual).toEqual(expected);
  if(label.startsWith('valid')) expect(expected.ok).toEqual(value); else expect(expected.error).toMatch(/^inspector protocol: /);
});

async function applyWith(module,{injected,response}) {
  const calls=[];
  const ctx={effect:()=>{},on:()=>{},logger:{warn:(message,error)=>calls.push(['warn',message,String(error)]),error:(message)=>calls.push(['error',message])}};
  vi.stubGlobal('fetch',vi.fn(async(route)=>{calls.push(['fetch',route]);return response;}));
  if(injected!==undefined) globalThis.__DSH_INSPECTOR__=injected;
  let thrown;
  try { await module.apply(ctx); } catch(error) { thrown=String(error); }
  finally { vi.unstubAllGlobals(); delete globalThis.__DSH_INSPECTOR__; }
  return {calls,thrown};
}

it('register.js rejects an invalid injected bootstrap with the original parser error, like the original plugin',async()=>{
  const bad={...validBootstrap(),endpoint:'ws://10.0.0.1:1/'};
  const expected=await applyWith(originalPlugin,{injected:bad}),actual=await applyWith(plugin,{injected:bad});
  expect(actual).toEqual(expected);
  expect(actual.thrown).toBe('Error: inspector protocol: Client bootstrap endpoint must use ws on 127.0.0.1');
});

// --- Client transport and query service over the original wire protocol (plugin.client.spec.ts) ---
// Each client (the original plugin on the original cordis, the port on the product's cordis) runs against the same
// scripted Worker side; frames are compared after normalizing generated identities and clock readings.
import {Context as OriginalContext} from '../../../../dsh-rust-port-checks/original-841f76d/vendor/cordis/src/index.ts';
import {Context as ProductContext} from '../../../app/src/ported/vendor/cordis/src/index.js';
import {FakeWebSocket,normalizeFrames,panelServices} from './inspector-helpers.js';

const transportBootstrap={endpoint:'ws://127.0.0.1:9230/ingest',protocol:'dsh-inspector-v0-token',maxQueuedRecords:16,
  maxQueuedBytes:16_384,maxRecordsPerFrame:8,maxFrameBytes:32_768,reconnectBaseMs:10,reconnectMaxMs:20,queryTimeoutMs:100,
  maxRuntimeObjectsPerSession:100,maxRuntimePropertiesPerResult:100,maxClientSourceBytes:1_048_576,maxCordisNodes:100};

async function startClient(module,Context,{injected=transportBootstrap,fetchResponse}={}) {
  FakeWebSocket.sockets.length=0;
  vi.stubGlobal('WebSocket',FakeWebSocket);
  if(fetchResponse) vi.stubGlobal('fetch',vi.fn(async()=>fetchResponse()));
  else globalThis.__DSH_INSPECTOR__=injected;
  const ctx=new Context();
  const services=panelServices();
  ctx.provide('slots',services.slots);ctx.provide('shortcuts',services.shortcuts);ctx.provide('locale',services.locale);
  const fiber=ctx.plugin({name:module.name,inject:module.inject,apply:module.apply});
  await fiber.await();
  const cleanup=async()=>{
    try { await fiber.dispose(); await ctx.fiber.dispose(); }
    finally { vi.unstubAllGlobals(); delete globalThis.__DSH_INSPECTOR__; sessionStorage.clear(); FakeWebSocket.sockets.length=0; }
  };
  return {ctx,services,fiber,cleanup};
}
const accept=socket=>{
  const open=socket.frames()[0];
  socket.receive({v:0,t:'source/accepted',sourceId:open.source.sourceId,generation:open.source.generation});
  return open;
};

async function scriptedSession(module,Context) {
  const {ctx,services,fiber,cleanup}=await startClient(module,Context);
  const trace={};
  try {
    const socket=FakeWebSocket.sockets[0];
    trace.socket={url:socket.url,protocol:socket.protocol};
    socket.open();
    const open=accept(socket);
    await vi.waitFor(()=>expect(services.registered.some(entry=>entry.name==='shell.bottom')).toBe(true));
    trace.registered=services.registered.map(({component,...entry})=>entry);
    trace.service=typeof ctx.inspector?.cordis?.getTree;
    const tree=ctx.inspector.cordis.getTree();
    const request=socket.frames().find(frame=>frame.t==='query/request');
    socket.receive({v:0,t:'query/response',sourceId:open.source.sourceId,generation:open.source.generation,requestId:request.requestId,
      outcome:{ok:true,result:{op:'cordis-tree/get',tree:{schemaVersion:0,host:null,clients:[]}}}});
    trace.tree=await tree;
    ctx.inspector.publish('client/probe',{ready:true},7);
    await vi.waitFor(()=>expect(socket.frames().some(frame=>frame.t==='source/append')).toBe(true));
    await fiber.dispose();
    trace.closed=socket.readyState;
    trace.frames=normalizeFrames(socket.frames());
  } finally { await cleanup(); }
  return trace;
}

it('Client transport: a valid bootstrap opens the source, publishes ctx.inspector, registers shell.bottom and round-trips a query',async()=>{
  const expected=await scriptedSession(originalPlugin,OriginalContext);
  const actual=await scriptedSession(plugin,ProductContext);
  expect(actual).toEqual(expected);
  expect(expected.socket).toEqual({url:transportBootstrap.endpoint,protocol:transportBootstrap.protocol});
  expect(expected.registered).toEqual([{shortcut:'inspector.toggle'},{name:'shell.bottom',locale:'inspectorPanel'}]);
  expect(expected.tree).toEqual({schemaVersion:0,host:null,clients:[]});
  expect(expected.frames.map(frame=>frame.t)).toEqual(expect.arrayContaining(['source/open','source/replace','query/request','source/append','source/close']));
});

async function reconnectSession(module,Context) {
  const delays=[];
  const nativeSetTimeout=globalThis.setTimeout;
  vi.spyOn(Math,'random').mockReturnValue(0.5);
  vi.spyOn(globalThis,'setTimeout').mockImplementation((fn,ms,...args)=>{delays.push(ms);return nativeSetTimeout(fn,ms,...args);});
  const {cleanup}=await startClient(module,Context);
  try {
    delays.length=0;
    const sources=[];
    for(let attempt=0;attempt<3;attempt++) {
      const socket=FakeWebSocket.sockets[attempt];
      socket.open();
      sources.push(socket.frames()[0].source);
      if(attempt===0) accept(socket);
      socket.close();
      await vi.waitFor(()=>expect(FakeWebSocket.sockets).toHaveLength(attempt+2));
    }
    const sourceIds=new Set(sources.map(source=>source.sourceId));
    const generations=new Set(sources.map(source=>source.generation));
    return {delays:delays.filter(ms=>ms!==transportBootstrap.queryTimeoutMs),sourceIds:sourceIds.size,generations:generations.size,sockets:FakeWebSocket.sockets.length};
  } finally { vi.restoreAllMocks(); await cleanup(); }
}

it('Client transport reconnects with the bounded backoff policy, keeping the source id and rotating the generation',async()=>{
  const expected=await reconnectSession(originalPlugin,OriginalContext);
  const actual=await reconnectSession(plugin,ProductContext);
  expect(actual).toEqual(expected);
  // reconnectBaseMs 10, reconnectMaxMs 20, Math.random 0.5: cap/2 + cap/4. The second close happens before an
  // acceptance, so its attempt counter grows; the first accepted connection reset it.
  expect(expected).toMatchObject({sourceIds:1,generations:3,sockets:4});
  expect(expected.delays.slice(0,3)).toEqual([7.5,15,15]);
});

it('Client transport fetches the HTTP bootstrap and reuses the source after a connection reset',async()=>{
  const run=async(module,Context)=>{
    const {ctx,cleanup}=await startClient(module,Context,{fetchResponse:()=>Response.json(transportBootstrap)});
    try {
      const before=FakeWebSocket.sockets.length;
      ctx.emit('connection/reset');
      await new Promise(resolve=>setTimeout(resolve,20));
      return {service:ctx.get('inspector')!==undefined,before,after:FakeWebSocket.sockets.length};
    } finally { await cleanup(); }
  };
  const expected=await run(originalPlugin,OriginalContext),actual=await run(plugin,ProductContext);
  expect(actual).toEqual(expected);
  expect(expected).toEqual({service:true,before:1,after:1});
});

// --- Same scenario over a real loopback WebSocket server (the original package's `ws` dependency) ---
// The client side uses ws's WebSocket too: Node's built-in (undici) WebSocket cannot dispatch into jsdom's Event classes.
import {WebSocket as NodeWebSocket,WebSocketServer} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/inspector/node_modules/ws/wrapper.mjs';

async function realServerSession(module,Context) {
  const server=new WebSocketServer({host:'127.0.0.1',port:0,handleProtocols:protocols=>protocols.has(transportBootstrap.protocol)?transportBootstrap.protocol:false});
  await new Promise(resolve=>server.once('listening',resolve));
  const received=[];const handshakes=[];
  server.on('connection',(socket,request)=>{
    handshakes.push({path:request.url,protocol:socket.protocol});
    socket.on('message',data=>{
      const frame=JSON.parse(String(data));received.push(frame);
      if(frame.t==='source/open') socket.send(JSON.stringify({v:0,t:'source/accepted',sourceId:frame.source.sourceId,generation:frame.source.generation}));
      if(frame.t==='query/request') socket.send(JSON.stringify({v:0,t:'query/response',sourceId:frame.sourceId,generation:frame.generation,
        requestId:frame.requestId,outcome:{ok:true,result:{op:'cordis-tree/get',tree:{schemaVersion:0,host:null,clients:[]}}}}));
    });
  });
  const bootstrap={...transportBootstrap,endpoint:`ws://127.0.0.1:${server.address().port}/ingest`,queryTimeoutMs:2000};
  const ctx=new Context();const services=panelServices();
  ctx.provide('slots',services.slots);ctx.provide('shortcuts',services.shortcuts);ctx.provide('locale',services.locale);
  globalThis.__DSH_INSPECTOR__=bootstrap;
  vi.stubGlobal('WebSocket',NodeWebSocket);
  const fiber=ctx.plugin({name:module.name,inject:module.inject,apply:module.apply});
  try {
    await fiber.await();
    await vi.waitFor(()=>expect(received.some(frame=>frame.t==='source/replace')).toBe(true),{timeout:5000});
    await vi.waitFor(()=>expect(services.registered.some(entry=>entry.name==='shell.bottom')).toBe(true));
    const tree=await ctx.inspector.cordis.getTree();
    await fiber.dispose();
    await vi.waitFor(()=>expect(received.at(-1)?.t).toBe('source/close'),{timeout:5000});
    return {handshakes,tree,registered:services.registered.map(({component,...entry})=>entry),frames:normalizeFrames(received)};
  } finally {
    delete globalThis.__DSH_INSPECTOR__;sessionStorage.clear();
    await ctx.fiber.dispose();vi.unstubAllGlobals();
    for(const client of server.clients) client.terminate();
    await new Promise(resolve=>server.close(resolve));
  }
}

it('Client transport over a real ws server: subprotocol handshake, accepted source, panel, query round trip, close',async()=>{
  const expected=await realServerSession(originalPlugin,OriginalContext);
  const actual=await realServerSession(plugin,ProductContext);
  expect(actual).toEqual(expected);
  expect(expected.handshakes).toEqual([{path:'/ingest',protocol:transportBootstrap.protocol}]);
  expect(expected.tree).toEqual({schemaVersion:0,host:null,clients:[]});
  const kinds=expected.frames.map(frame=>frame.t);
  expect(kinds[0]).toBe('source/open');expect(kinds.at(-1)).toBe('source/close');
  expect(kinds).toEqual(expect.arrayContaining(['source/replace','query/request','source/append']));
});
