import {observeNativeInput,forgetNativeFocus} from './native-browser-focus.js';
import { Channel, invoke } from '@tauri-apps/api/core';
import { ElectronWebViewImpl } from './ported/packages/client/ui-sidebar-browser/src/client/electron/ElectronWebViewImpl.js';
import css from './ported/packages/client/ui-sidebar-browser/src/client/view/Browser.module.css';

function boundsFor(element) {
  const rect = element.getBoundingClientRect();
  let left = Math.max(0, rect.left), top = Math.max(0, rect.top);
  let right = Math.min(innerWidth, rect.right), bottom = Math.min(innerHeight, rect.bottom);
  let painted = element.isConnected && !document.hidden;
  for (let node = element; painted && node; node = node.parentElement) {
    const style = getComputedStyle(node);
    painted = style.display !== 'none' && style.visibility === 'visible' &&
      style.opacity !== '0' && style.contentVisibility !== 'hidden';
    if (node === element) continue;
    const clipX = style.overflowX && style.overflowX !== 'visible';
    const clipY = style.overflowY && style.overflowY !== 'visible';
    if (!clipX && !clipY) continue;
    const box = node.getBoundingClientRect();
    const x = box.left + node.clientLeft, y = box.top + node.clientTop;
    if (clipX) { left = Math.max(left, x); right = Math.min(right, x + node.clientWidth); }
    if (clipY) { top = Math.max(top, y); bottom = Math.min(bottom, y + node.clientHeight); }
  }
  const edge = value => Math.round(value * devicePixelRatio);
  const x = edge(rect.left), y = edge(rect.top);
  const width = Math.max(0, edge(rect.right) - x), height = Math.max(0, edge(rect.bottom) - y);
  // Round absolute edges once so neighbouring regions meet at fractional Windows scales.
  const clip = {left: edge(left) - x, top: edge(top) - y, right: edge(right) - x, bottom: edge(bottom) - y};
  let visible = painted && clip.right > clip.left && clip.bottom > clip.top;
  if (visible) {
    // Hide the native child when a sampled point is covered by a shell overlay.
    const dx = Math.min(1, (right - left) / 2), dy = Math.min(1, (bottom - top) / 2);
    const points = [[left + dx, top + dy], [right - dx, top + dy],
      [left + dx, bottom - dy], [right - dx, bottom - dy], [(left + right) / 2, (top + bottom) / 2]];
    visible = points.every(([px, py]) => element.contains(document.elementFromPoint(px, py)));
  }
  return {x, y, width, height, visible, clip};
}

// The shared navigation controller observes this event target. The object is confined
// to the trusted renderer, and the external document receives no desktop bridge.
class NativeGuest extends EventTarget {
  constructor(reservation) {
    super();
    this.reservation = reservation;
    this.navigationRevision = 0;
    this.nativeNavigationId = undefined;
    this.awaitingNavigation = false;
    this.nativeFailure = undefined;
    this.element = document.createElement('div');
    this.element.className = css.webview;
    this.element.dataset.sidebarBrowserFrame = 'webview';
    this.element.setAttribute('name',reservation.lease);
    this.state = {url:'',title:'',canGoBack:false,canGoForward:false,loading:false};
  }
  notify(name, properties = {}) {
    if (!this.closed) this.dispatchEvent(Object.assign(new Event(name), properties));
  }
  async attach() {
    const initial = boundsFor(this.element);
    this.sent = JSON.stringify(initial);
    this.visibility = () => this.requestBounds();
    document.addEventListener('visibilitychange',this.visibility);
    const events = new Channel(data => {
      if (this.closed) return;
      if (data.kind === 'start' || data.kind === 'in-page') {
        this.awaitingNavigation = false;
        this.nativeNavigationId = data.navigationId;
        if (data.kind === 'start') this.nativeFailure = undefined;
      }
      const failed = data.kind === 'failure' || data.kind === 'canceled';
      if ((failed || data.kind === 'stop') &&
          (this.awaitingNavigation || this.nativeNavigationId !== data.navigationId)) return;
      this.state = failed ? {...this.state,loading:false} : data;
      switch (data.kind) {
        case 'start': this.notify('did-start-navigation',{isMainFrame:true}); break;
        case 'commit': this.notify('did-navigate'); break;
        case 'in-page': this.notify('did-navigate-in-page',{isMainFrame:true}); break;
        case 'history': this.notify(data.loading ? 'did-start-loading' : 'did-stop-loading'); break;
        case 'title': this.notify('page-title-updated'); break;
        case 'stop': this.notify('did-stop-loading'); break;
        case 'failure': {
          const failure = {errorCode:data.errorCode ?? undefined,errorDescription:data.errorDescription ?? undefined};
          if (this.nativeFailure && this.nativeFailure.errorCode === failure.errorCode &&
              this.nativeFailure.errorDescription === failure.errorDescription) break;
          this.nativeFailure = failure;
          this.notify('did-fail-load',{isMainFrame:true,...failure});
          break;
        }
        case 'canceled':
          // A late exact cancellation can supersede an earlier generic failure.
          if (this.nativeFailure) this.notify('did-start-navigation',{isMainFrame:true});
          this.nativeFailure = undefined;
          this.notify('did-stop-loading');
          break;
        case 'lost': this.notify('render-process-gone'); break;
      }
    });
    try {
      const focus = new Channel(change => {
        if (!this.closed) observeNativeInput(this.element,this.reservation.lease,change);
      });
      await invoke('browser_attach',{...this.reservation,bounds:initial,events,focus});
      if (this.closed) return;
      this.ready = true;
      this.notify('dom-ready');
      const draw = () => {
        if (this.closed) return;
        this.requestBounds();
        this.animation = requestAnimationFrame(draw);
      };
      draw();
    } catch (error) { this.failedAttach(error); }
  }
  failedAttach(error) {
    if (this.closed) return;
    console.error('Desktop browser guest attachment failed',error);
    this.notify('render-process-gone');
  }
  requestBounds() {
    if (this.closed || !this.ready || this.positioning) return;
    const bounds = boundsFor(this.element);
    const key = JSON.stringify(bounds);
    if (this.sent === key) return;
    this.positioning = true;
    invoke('browser_bounds',{lease:this.reservation.lease,bounds}).then(() => {
      this.sent = key;
    }).catch(error => this.failedAttach(error)).finally(() => {
      this.positioning = false;
      if (!this.closed) this.requestBounds();
    });
  }
  execute(command,url) {
    if (command !== 'clearHistory') {
      this.awaitingNavigation = true;
      this.nativeFailure = undefined;
    }
    return invoke('browser_navigate',{lease:this.reservation.lease,command,url});
  }
  loadURL(url) {
    this.navigationRevision++;
    return this.execute('load',url);
  }
  act(command) {
    // Electron throws command errors synchronously. Tauri may report one after a
    // subsequent navigation already owns the frame. Clearing history is bookkeeping
    // for the current document and does not issue a new navigation.
    const revision = command === 'clearHistory' ? this.navigationRevision : ++this.navigationRevision;
    this.execute(command).catch(error => {
      if (!this.closed && this.navigationRevision === revision) {
        console.error('Desktop browser navigation failed',error);
        this.notify('did-fail-load',{isMainFrame:true});
      }
    });
  }
  clearHistory() { this.act('clearHistory'); }
  goBack() { this.act('goBack'); }
  goForward() { this.act('goForward'); }
  reload() { this.act('reload'); }
  getURL() { return this.state.url; }
  getTitle() { return this.state.title; }
  isLoading() { return this.state.loading; }
  canGoBack() { return this.state.canGoBack; }
  canGoForward() { return this.state.canGoForward; }
  remove() {
    this.closed = true;
    forgetNativeFocus(this.element);
    cancelAnimationFrame(this.animation);
    document.removeEventListener('visibilitychange',this.visibility);
    this.element.remove();
  }
}

class NativePresentation {
  constructor(events) { this.events = events; }
  mount(id) {
    const host = document.getElementById(id);
    if (!host) throw Error('Native browser container is not mounted');
    if (this.host) this.events.unmounted();
    this.host = host;
    this.events.mounted();
    return () => {
      if (this.host !== host) return;
      this.events.unmounted();
      this.host = undefined;
    };
  }
  createElement(reservation) { return new NativeGuest(reservation); }
  present(guest) {
    if (!this.host) throw Error('Missing native browser container');
    this.clear();
    this.guest = guest;
    this.host.append(guest.element);
    void guest.attach().catch(error => guest.failedAttach(error));
  }
  show(title) { this.guest?.element.setAttribute('aria-label',title); }
  clear() { this.guest?.remove(); this.guest = undefined; }
  dispose() { this.clear(); this.host = undefined; }
}

export function createNativePage(options, bridge, workspace) {
  const presentation = new NativePresentation({mounted: () => frame.attach(), unmounted: () => frame.detach()});
  const frame = new ElectronWebViewImpl(options,bridge,workspace,presentation);
  return {frame,presentation};
}

