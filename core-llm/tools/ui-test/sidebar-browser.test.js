import { afterEach, expect, it, vi } from 'vitest';
import { flushSync } from 'svelte';
import { createSubscriber } from 'svelte/reactivity';
import { apply } from '../../app/src/sidebar-browser-plugin.js';
import { browserAddressCheckpoint } from '../../app/src/ported/packages/client/ui-sidebar-browser/src/client/browser/BrowserPersistence.ts';
import { mountComponent } from './mount.svelte.js';

const tabId = 'tab1', session = 'browser-plugin-windows-test';
const teardown = [];
afterEach(async () => {
  while (teardown.length) await teardown.pop()();
  localStorage.clear();
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

function registered(createNativePage) {
  const entries = new Map(), messages = {}, tabKinds = [];
  const ctx = {
    locale: { bind: () => key => messages[key], register: (_namespace, all) => {Object.assign(messages, all.en);} },
    sidebarRight: {openTabs: {getSnapshot: () => [{sessionId:session, tabId}]}},
    sidebarRightTabs: {register: value => {tabKinds.push(value);}},
    shortcuts: {register: () => {}}, workspaces: {list: {}},
    effect(register) { const dispose = register(); if (typeof dispose === 'function') teardown.push(dispose); },
    inject(_dependencies, register) {register(ctx);},
    slots: {
      inject(_name, register) { return register(); },
      register(options, component) { entries.set(options.name, {options, component}); }
    }
  };
  apply(ctx, createNativePage);
  const body = entries.get('sidebar.right.pane.tab');
  const title = entries.get('sidebar.right.pane.tab.title');
  expect(body.options.store).toBe(title.options.store);
  const store = body.options.store.create(session);
  const controls = body.options.inject(session, store.actions);
  return {body, title, store, controls, messages, tabKind: tabKinds[0]};
}

function read(source) {
  const subscribe = createSubscriber(listener => source.subscribe(listener));
  return () => { subscribe(); return source.getSnapshot(); };
}

function mountViews(fixture) {
  const {body, title, controls, store, messages} = fixture;
  const lifetime = new AbortController();
  const refresh = [];
  const tab = {id:tabId, title:'Browser', navigation:{}, signal:lifetime.signal, actions:{
    bindCommands(value) {refresh.push(value); return () => refresh.splice(refresh.indexOf(value),1);},
    openTab:vi.fn()
  }};
  const readStore = read(store);
  let held, readFrame;
  const props = {...controls, actions:store.actions, t:key=>messages[key], useTabInfo:()=>({tab}),
    useStore:select=>select(readStore()), useBrowserState(id) {
      const source = controls.keyedHooks.browserState(id);
      if (held !== source) { held = source; readFrame = source && read(source); }
      return readFrame?.();
    }};
  const root = document.createElement('section'), header = document.createElement('h2');
  document.body.append(header,root);
  const titleView = mountComponent(title.component,header,props);
  const bodyView = mountComponent(body.component,root,props);
  teardown.push(async () => {
    await bodyView.destroy(); await titleView.destroy(); lifetime.abort();
  });
  return {root,header,refresh};
}

it('retains a desktop checkpoint without opening the native page on mount', () => {
  vi.stubGlobal('dshDesktop',{protocolVersion:1,browser:{}});
  const load = vi.fn();
  const createNativePage = vi.fn(() => ({
    presentation:{mount: () => () => {}},
    frame:{getSnapshot:()=>({loading:false,canGoBack:false,canGoForward:false,address:'empty'}),
      subscribe:()=>()=>{},loadUrl:load,dispose:async()=>{}}
  }));
  const fixture = registered(createNativePage);
  expect(fixture.tabKind.keepMounted).toBe(true);
  const target = {kind:'https',url:'https://example.test/',title:'Saved title'};
  fixture.store.actions.replace(tabId,browserAddressCheckpoint(target,1));
  const {root,header} = mountViews(fixture);
  expect(header.textContent).toBe('Saved title');
  expect(root.querySelector('input').value).toBe(target.url);
  expect(createNativePage).toHaveBeenCalledOnce();
  expect(load).not.toHaveBeenCalled();
  expect(root.querySelector('iframe')).toBeNull();
  root.querySelector('section button').click();
  expect(load).toHaveBeenCalledWith({...target,title:'example.test'});
});

it('updates draft errors, history, title and refresh through the registered web provider', () => {
  vi.stubGlobal('dshDesktop',undefined);
  const fixture = registered(() => { throw Error('web must use its own provider'); });
  expect(fixture.tabKind.keepMounted).toBe(false);
  const {root,header,refresh} = mountViews(fixture);
  const input = root.querySelector('input');
  // Flush the input update before submitting, as two native user events do.
  const enter = text => {
    flushSync(() => { input.value=text; input.dispatchEvent(new Event('input',{bubbles:true})); });
    flushSync(() => root.querySelector('form').dispatchEvent(new Event('submit',{bubbles:true,cancelable:true})));
  };
  expect(header.textContent).toBe('Browser');
  enter('file:///tmp/refused');
  expect(root.querySelector('[role=alert]').textContent).toBe(fixture.messages['error.protocol']);
  expect(root.querySelector('iframe')).toBeNull();
  enter('example.test/one'); enter('example.test/two');
  expect(root.querySelector('iframe').getAttribute('src')).toBe('https://example.test/two');
  expect(header.textContent).toBe('example.test');
  const back = Array.from(root.querySelectorAll('button')).find(el=>el.ariaLabel===fixture.messages.back || el.getAttribute('aria-label')===fixture.messages.back);
  flushSync(() => back.click());
  expect(input.value).toBe('https://example.test/one');
  expect(refresh).toHaveLength(1);
  flushSync(() => refresh[0].refresh());
  expect(root.querySelector('iframe').getAttribute('src')).toBe(input.value);
});

