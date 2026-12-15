import {BROWSER_ID} from '../../app/src/ported/packages/client/ui-sidebar-browser/src/client/definition.js';
import {tabSeats} from '../../app/src/guide-slots.js';
import { afterEach, expect, it, vi } from 'vitest';
import { installProductServices } from '../../app/src/product-services.js';
import { browserOpenDestination } from '../../app/src/sidebar-popup-destination.js';
import { createDesktopBrowserBridge } from '../../app/src/browser-bridge.js';
import { originalPopupGuest } from '../reference-browser-guests.mjs';
import { findTabPane } from '../../app/src/client-modules/packages/client/ui-dockkit/src/client/index.js';

afterEach(() => { localStorage.clear(); vi.unstubAllGlobals(); });

it.skipIf(process.platform !== 'win32')('routes pinned popup decisions to the issuing session and pane through the live sidebar services', async () => {
  const services = installProductServices(undefined,{connect:() => () => {}});
  await services.ready();
  const {ctx,sidebar} = services;
  let releaseHold, off;
  try {
    ctx.slots.register({name:'root',children:{
      ...tabSeats
    }}, () => {});
    await vi.waitFor(() => expect(ctx.slots.entriesOfSlot('sidebar.right.pane.tab').some(e => e.options.key === BROWSER_ID)).toBe(true));
    sidebar.select('first');
    const record = sidebar.record('first');
    const model = ctx.sidebarRight;
    model.openTab('browser');
    const layout = () => record.store.getSnapshot().bySession.first.layout;
    const sourceId = Object.keys(layout().tabs)[0];
    const held = model.tabDomain.occurrence('first',{id:sourceId});
    releaseHold = sidebar.retain(record,sourceId,held.signal);
    await vi.waitFor(() => expect(held.paneId).toBe(layout().activePaneId));
    let dispatch;
    const bridge = createDesktopBrowserBridge({on:(_name,fn)=>{dispatch=fn;}});
    const guest = originalPopupGuest((_name,payload)=>dispatch({},payload));
    off = bridge.onOpenRequested(guest.lease,browserOpenDestination({actions:held.tabActions}));
    const link = 'https://example.test:443/a?b=1#h';
    expect(guest.request(link)).toBe('deny');
    guest.ready();
    // A background tab can request a destination while another session is selected.
    sidebar.select('other');
    for (const [url,post] of [[link,{data:[]}],['http://127.0.0.1:4518/'],['https://user@example.test/'],['about:blank']])
      expect(guest.request(url,post)).toBe('deny');
    expect(Object.keys(layout().tabs)).toEqual([sourceId]);
    for (let i=0;i<2;i++) expect(guest.request(link)).toBe('deny');
    const opened = Object.keys(layout().tabs).filter(id=>id!==sourceId);
    expect(opened).toHaveLength(2);
    for (const id of opened) {
      expect(findTabPane(layout(),id).id).toBe(findTabPane(layout(),sourceId).id);
      expect(model.tabDomain.occurrence('first',{id}).navigation.getSnapshot().params.url)
        .toBe('https://example.test/a?b=1#h');
    }
    expect(Object.keys(sidebar.record('other').store.getSnapshot().bySession.other.layout.tabs)).toHaveLength(0);
    await guest.release();
    expect(guest.request(link)).toBe('deny');
    expect(Object.keys(layout().tabs)).toHaveLength(3);
  } finally { off?.(); releaseHold?.(); await services.dispose(); }
});
