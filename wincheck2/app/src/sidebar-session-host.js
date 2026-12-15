import { DockSessionLifetime } from './dock-session-lifetime.js';
import { createSnapshotStore } from './ported/packages/client/store/src/client/index.ts';
import { createSidebarRightController } from './client-modules/packages/client/ui-sidebar-right/src/client/service.js';
import { SidebarRightTabRegistry } from './client-modules/packages/client/ui-sidebar-right/src/client/tab-registry.js';
import { createSidebarRightStore } from './client-modules/packages/client/ui-sidebar-right/src/client/stores.js';
import { defaultSeed } from './client-modules/packages/client/ui-sidebar-right/src/client/contract/seed.js';
import {registerGuide} from './guide-slots.js';
import { guideDefinition } from './client-modules/packages/client/ui-sidebar-right/src/client/tabs/guide/definition.js';
import { observeSidebarFocus } from './client-modules/packages/client/ui-sidebar-right/src/client/focus.js';
import { openWithPaneFocus, closeWithPaneFocus } from './client-modules/packages/client/ui-sidebar-right/src/client/shell/close-focus.js';
import { registerSidebarShortcuts } from './client-modules/packages/client/ui-sidebar-right/src/client/shortcuts.js';
import * as words from './ported/packages/client/ui-sidebar-right/src/client/locales.ts';

// The workspace picker currently selects the foreground Session. A mounted
// desktop browser body keeps its Session surface until the occurrence closes.
const emptySessions = {byId:{}, projectionsBySession:{}};

export function installSidebar(ctx) {
  const tabs = new SidebarRightTabRegistry(ctx);
  const views = createSnapshotStore([]);
  const t = ctx.locale.bind('sidebarRight');
  const service = createSidebarRightController(tabs, (address, signal) => ctx.resources.pin(address, signal), {
    autoFullscreen: () => document.documentElement.clientWidth < 768,
    openWithFocus: (id, open) => openWithPaneFocus(document, id, open),
    closeWithFocus: (id, pane, close) => closeWithPaneFocus(document, id, pane, close)
  });
  ctx.provide('sidebarRightTabs', tabs);
  ctx.provide('sidebarRight', service.controller);
  ctx.effect(() => ctx.locale.register('sidebarRight', words), 'sidebar: locale');
  ctx.effect(() => tabs.register(guideDefinition(t)), 'sidebar: guide type');
  ctx.effect(() => registerGuide(ctx,tabs), 'sidebar: guide slots');
  ctx.effect(() => observeSidebarFocus(document), 'sidebar: focus');
  ctx.effect(() => registerSidebarShortcuts(ctx.shortcuts, service.controller, t, () => {
    void ctx.shortcuts.closeWindow().catch(error => console.error('Window close failed', error));
  }), 'sidebar: shortcuts');
  const handle = createSidebarRightStore(() => defaultSeed(tabs));
  const records = new Map();
  const owners = new Set();
  let generation = 0, selected;

  function publish() {
    views.set([...records.values()].sort((a,b) => a.id.localeCompare(b.id)).map(record =>
      ({id:record.id, generation:record.generation, selected:record.id === selected})));
  }
  function prune(record) {
    if (record.id === selected || record.life.hasRetainedTabs || records.get(record.id) !== record) return;
    records.delete(record.id);
    publish();
    record.life.retire();
  }
  function select(id, summaries = emptySessions) {
    if (id === selected) {
      records.get(id)?.summaries?.set(summaries);
      return;
    }
    records.get(selected)?.summaries?.set(emptySessions);
    selected = id;
    if (id !== undefined && !records.has(id)) {
      const store = handle.create(id);
      store.actions.open(id);
      const scope = ctx.plugin({name:'sidebar session', apply() {}});
      const release = service.adopt(id,store);
      const live = ctx.get('sessions')?.list;
      const observed = live ? undefined : createSnapshotStore(summaries);
      const binding = {key:id,ctx:scope.ctx,props:{sessionId:id},hooks:{sessions:live ?? observed},keyedHooks:{}};
      const record = {id,store,scope,binding,summaries:observed,generation:++generation};
      record.life = new DockSessionLifetime(() => prune(record),owner => owners.delete(owner),() => {
        release();
        void scope.dispose();
      });
      owners.add(record.life);
      records.set(id, record);
    }
    records.get(id)?.summaries?.set(summaries);
    service.show(id);
    for (const record of records.values()) prune(record);
    publish();
  }
  ctx.effect(() => () => {
    selected = undefined;
    service.show(undefined);
    service.controller.tabDomain.dispose();
    records.clear();
    publish();
    for (const owner of owners) owner.dispose();
  }, 'sidebar: sessions');
  return {
    views, select, measure:service.measure,
    record: id => records.get(id),
    mount: record => record.life.mount(),
    retain: (record, tabId, signal) => record.life.retainTab(tabId,signal)
  };
}
