// Fake Cordis context for the inspector parity tests: runs registerInspectorPage's slot generator and records the
// shortcut and slot registrations (including the component), so both the original and the port can be compared.
import {store} from './experimental-ui-kit.js';
export function fakeContext() {
  const calls=[];
  const shortcuts=[];
  let slot;
  const ctx={
    effect:(fn,label)=>{calls.push(['effect',label??null]);fn();},
    locale:{register:(ns,dicts)=>{calls.push(['locale.register',ns,Object.keys(dicts).sort()]);return()=>{};},bind:()=>key=>key},
    slots:{
      inject:(name,gen)=>{calls.push(['slots.inject',name]);for(const value of gen()) void value;},
      register:(options,component)=>{calls.push(['slots.register',{...options,inject:typeof options.inject}]);slot={options,component};return()=>{};},
    },
    shortcuts:{register:(entry)=>{calls.push(['shortcuts.register',{...entry,label:entry.label(),resolve:typeof entry.resolve}]);shortcuts.push(entry);return()=>{};},
      catalog:store([])},
  };
  return {ctx,calls,shortcuts,get slot(){return slot;}};
}

// --- Client transport harness (packages/experimental/inspector/tests/plugin.client.spec.ts FakeWebSocket) ---
/** In-process WebSocket double: the test plays the Inspector Worker side of the original wire protocol. */
export class FakeWebSocket extends EventTarget {
  static CONNECTING=0;static OPEN=1;static CLOSING=2;static CLOSED=3;
  static sockets=[];
  sent=[];readyState=FakeWebSocket.CONNECTING;bufferedAmount=0;
  constructor(url,protocols){super();this.url=String(url);this.protocol=typeof protocols==='string'?protocols:protocols?.[0]??'';FakeWebSocket.sockets.push(this);}
  send(data){this.sent.push(data);}
  close(){if(this.readyState===FakeWebSocket.CLOSED) return;this.readyState=FakeWebSocket.CLOSED;this.dispatchEvent(new Event('close'));}
  open(){this.readyState=FakeWebSocket.OPEN;this.dispatchEvent(new Event('open'));}
  receive(value){this.dispatchEvent(new MessageEvent('message',{data:JSON.stringify(value)}));}
  frames(){return this.sent.map(value=>JSON.parse(value));}
}

/** Fake slots/shortcuts/locale services; records the shell.bottom registration the panel makes. */
export function panelServices() {
  const registered=[];
  const slots={inject:(name,gen)=>{const disposers=[];for(const value of gen()) disposers.push(value);return()=>{for(const d of disposers) d?.();};},
    register:(options,component)=>{registered.push({name:options.name,locale:options.locale,component});return()=>{};}};
  const shortcuts={register:entry=>{registered.push({shortcut:entry.id});return()=>{};},catalog:{getSnapshot:()=>[],subscribe:()=>()=>{}}};
  const locale={register:()=>()=>{},bind:()=>key=>key};
  return {registered,slots,shortcuts,locale};
}

const UUID=/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;
/**
 * Normalize Client frames for comparison: generated identities by first-seen order, clock readings and the
 * Cordis tree body (which lists each implementation's own plugins) replaced by placeholders.
 */
export function normalizeFrames(frames) {
  const ids=new Map();
  const id=value=>{if(!ids.has(value)) ids.set(value,'<id'+ids.size+'>');return ids.get(value);};
  const walk=(value,key)=>{
    if(typeof value==='string') return UUID.test(value)||/(Id|generation)$/.test(key??'')?id(value):value;
    if(typeof value==='number') return /(Ms|time|Time)$/.test(key??'')?'<n>':value;
    if(Array.isArray(value)) return value.map(item=>walk(item));
    if(value&&typeof value==='object'){
      if(value.topic==='cordis/tree') return {...value,monotonicMs:'<n>',payload:{schemaVersion:value.payload?.schemaVersion,truncated:value.payload?.truncated}};
      return Object.fromEntries(Object.entries(value).map(([k,v])=>[k,walk(v,k)]));
    }
    return value;
  };
  return frames.map(frame=>walk(frame));
}
