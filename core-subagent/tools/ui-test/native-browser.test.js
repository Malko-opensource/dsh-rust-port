import { afterEach, expect, it, vi } from 'vitest';
import { createNativePage } from '../../app/src/native-browser-page.js';

const { invoke } = vi.hoisted(() => ({invoke: vi.fn()}));
vi.mock('@tauri-apps/api/core', () => ({
  invoke,
  Channel: class { constructor(listener) { this.onmessage = listener; } }
}));

let page;
afterEach(async () => {
  await page?.frame.dispose();
  page = undefined;
  document.body.replaceChildren();
  invoke.mockReset();
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

function mountNative() {
  const host = document.createElement('div');
  host.id = 'native-viewport';
  document.body.append(host);
  let paint;
  vi.stubGlobal('requestAnimationFrame', callback => { paint = callback; return 1; });
  vi.stubGlobal('cancelAnimationFrame', () => {});
  const bridge = {
    acquire: vi.fn(async () => ({lease:'tab-a', partition:'profile-a'})),
    release: vi.fn(async () => {}),
    onOpenRequested: () => () => {}
  };
  page = createNativePage({persist:vi.fn(),openRequested:vi.fn()}, bridge, async () => 'workspace-a');
  const unmount = page.presentation.mount(host.id);
  page.frame.loadUrl({kind:'https',url:'https://example.test/',title:'example.test'});
  return {bridge, host, frame:page.frame, unmount, paint:() => paint()};
}

function requested(name) { return invoke.mock.calls.filter(([command]) => command === name).map(([, args]) => args); }

it('binds native observations and commands to the active reservation', async () => {
  invoke.mockResolvedValue(undefined);
  const {frame, bridge, unmount} = mountNative();
  await vi.waitFor(() => expect(requested('browser_navigate')[0]?.command).toBe('load'));
  const [{events, lease, partition}] = requested('browser_attach');
  expect([lease, partition]).toEqual(['tab-a','profile-a']);
  const state = {url:'https://example.test/',title:'New title',loading:false,canGoBack:true,canGoForward:false};
  events.onmessage({...state, kind:'commit'});
  expect(frame.getSnapshot()).toMatchObject({address:'observed', target:{title:'New title'},canGoBack:true});
  events.onmessage({...state,kind:'in-page',url:'https://example.test/#inside'});
  expect(frame.getSnapshot().target.url).toBe('https://example.test/#inside');
  frame.goBack();
  expect(requested('browser_navigate').map(call => call.command)).toEqual(['load','clearHistory','goBack']);
  events.onmessage({...state,kind:'start',navigationId:'2',loading:true});
  events.onmessage({...state,kind:'failure',navigationId:'2',errorCode:-105,errorDescription:'ERR_NAME_NOT_RESOLVED'});
  expect(frame.getSnapshot().error).toEqual({code:-105,description:'ERR_NAME_NOT_RESOLVED'});
  unmount();
  await frame.dispose();
  const final = frame.getSnapshot();
  events.onmessage({...state,kind:'commit',title:'late event'});
  expect(frame.getSnapshot()).toBe(final);
  expect(bridge.release.mock.calls).toEqual([['tab-a']]);
});

it('keeps the requested address on a failed load, filters cancellation and clears the error on retry', async () => {
  invoke.mockResolvedValue(undefined);
  const {frame}=mountNative();
  await vi.waitFor(()=>expect(requested('browser_navigate')).toHaveLength(1));
  const [{events}]=requested('browser_attach');
  const state={url:'https://example.test/',title:'Requested',loading:false,canGoBack:false,canGoForward:false,navigationId:'70'};
  events.onmessage({...state,kind:'start',loading:true});
  events.onmessage({...state,kind:'failure',errorCode:-3,errorDescription:'ERR_ABORTED'});
  expect(frame.getSnapshot().error).toBeUndefined();
  events.onmessage({...state,kind:'failure',errorCode:-105,errorDescription:'ERR_NAME_NOT_RESOLVED'});
  expect(frame.getSnapshot()).toMatchObject({address:'requested',loading:false,target:{title:'example.test'},
    error:{code:-105,description:'ERR_NAME_NOT_RESOLVED'}});
  events.onmessage({...state,kind:'history',title:'Browser error page'});
  expect(frame.getSnapshot().target.title).toBe('example.test');
  frame.reload();
  expect(requested('browser_navigate').at(-1)).toMatchObject({command:'load',url:state.url});
  events.onmessage({...state,kind:'failure',errorCode:-102,errorDescription:'ERR_CONNECTION_REFUSED'});
  expect(frame.getSnapshot().error).toBeUndefined();
  events.onmessage({...state,kind:'start',navigationId:'71',loading:true});
  events.onmessage({...state,kind:'failure',errorCode:-102,errorDescription:'ERR_CONNECTION_REFUSED'});
  expect(frame.getSnapshot().error).toBeUndefined();
  events.onmessage({...state,kind:'commit',navigationId:'71',title:'Recovered'});
  events.onmessage({...state,kind:'stop',navigationId:'71',title:'Recovered'});
  events.onmessage({...state,kind:'failure',navigationId:'71',title:'Recovered'});
  events.onmessage({...state,kind:'canceled',navigationId:'71',title:'Recovered'});
  expect(frame.getSnapshot()).toMatchObject({address:'observed',loading:false,error:undefined,target:{title:'Recovered'}});
});

it('releases a pending attachment and ignores its eventual ready event', async () => {
  let attached;
  invoke.mockImplementation(command => command === 'browser_attach'
    ? new Promise(resolve => { attached = resolve; }) : Promise.resolve());
  const {frame, bridge, unmount} = mountNative();
  await vi.waitFor(() => expect(attached).toBeTypeOf('function'));
  unmount();
  attached();
  await frame.dispose();
  expect(bridge.release.mock.calls).toEqual([['tab-a']]);
  expect(requested('browser_navigate')).toEqual([]);
});

it('leaves the current navigation in place when an older native history command rejects', async () => {
  let rejectBack;
  invoke.mockImplementation((cmd, args) => cmd === 'browser_navigate' && args.command === 'goBack'
    ? new Promise((_, reject) => { rejectBack = reject; }) : Promise.resolve());
  const {frame} = mountNative();
  await vi.waitFor(() => expect(requested('browser_navigate')).toHaveLength(1));
  const [{events}] = requested('browser_attach');
  const state = {kind:'commit', url:'https://example.test/', title:'A', loading:false, canGoBack:true, canGoForward:false};
  events.onmessage(state);
  frame.goBack();
  frame.loadUrl({kind:'https',url:'https://example.test/b',title:'B'});
  events.onmessage({...state,url:'https://example.test/b',title:'B'});
  rejectBack(Error('late history error'));
  await Promise.resolve();
  expect(frame.getSnapshot()).toMatchObject({address:'observed',target:{title:'B'},error:undefined});
});

it('drops a lost guest and retries from its checkpoint with a new reservation', async () => {
  invoke.mockResolvedValue(undefined);
  const {frame,bridge} = mountNative();
  await vi.waitFor(() => expect(requested('browser_navigate')).toHaveLength(1));
  const [{events}] = requested('browser_attach');
  bridge.acquire.mockResolvedValueOnce({lease:'tab-b',partition:'profile-a'});
  const state={kind:'commit',url:'https://example.test/checkpoint',title:'Checkpoint',loading:false,canGoBack:false,canGoForward:false};
  events.onmessage(state);
  events.onmessage({...state,kind:'lost'});
  expect(frame.getSnapshot()).toMatchObject({loading:false,error:{code:undefined,description:undefined}});
  expect(bridge.release.mock.calls).toEqual([['tab-a']]);
  frame.reload();
  await vi.waitFor(() => expect(requested('browser_navigate')).toContainEqual({
    lease:'tab-b',command:'load',url:'https://example.test/checkpoint'
  }));
  events.onmessage({...state,title:'stale title'});
  expect(frame.getSnapshot().target.title).toBe('Checkpoint');
});

it('hides the child when a corner is covered and restores it after the overlay closes', async () => {
  invoke.mockResolvedValue(undefined);
  const {host, paint} = mountNative();
  await vi.waitFor(() => expect(requested('browser_navigate')).toHaveLength(1));
  const element = host.firstElementChild;
  vi.spyOn(element, 'getBoundingClientRect').mockReturnValue({left:10,top:10,right:210,bottom:110});
  const original = Object.getOwnPropertyDescriptor(document, 'elementFromPoint');
  let covered = false;
  Object.defineProperty(document, 'elementFromPoint', {configurable:true, value:(x,y) =>
    covered && x < 20 && y < 20 ? document.body : element});
  try {
    for (const expected of [true,false,true]) {
      covered = !expected;
      paint();
      await vi.waitFor(() => expect(requested('browser_bounds').at(-1)?.bounds.visible).toBe(expected));
    }
  } finally {
    if (original) Object.defineProperty(document, 'elementFromPoint', original);
    else delete document.elementFromPoint;
  }
});


it('keeps the whole page viewport when the window or a scroll container clips its left edge', async () => {
  invoke.mockResolvedValue(undefined);
  const {host, paint} = mountNative();
  await vi.waitFor(() => expect(requested('browser_navigate')).toHaveLength(1));
  const element = host.firstElementChild;
  vi.stubGlobal('devicePixelRatio', 1.25);
  host.style.overflowX = 'hidden';
  Object.defineProperty(host, 'clientWidth', {configurable:true, value:100});
  Object.defineProperty(host, 'clientHeight', {configurable:true, value:100});
  vi.spyOn(host, 'getBoundingClientRect').mockReturnValue({left:20,top:0,right:120,bottom:100});
  vi.spyOn(element, 'getBoundingClientRect').mockReturnValue({left:-20,top:0,right:180,bottom:80});
  const saved = Object.getOwnPropertyDescriptor(document, 'elementFromPoint');
  Object.defineProperty(document, 'elementFromPoint', {configurable:true, value:() => element});
  try {
    paint();
    await vi.waitFor(() => expect(requested('browser_bounds').at(-1)?.bounds).toEqual({
      x:-25,y:0,width:250,height:100,visible:true,clip:{left:50,top:0,right:175,bottom:100}
    }));
  } finally {
    if (saved) Object.defineProperty(document, 'elementFromPoint', saved);
    else delete document.elementFromPoint;
  }
});
