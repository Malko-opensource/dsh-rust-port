import {afterEach, beforeEach, expect, it, vi} from 'vitest';

const {startDesktop, disposeDesktop, failPage} = vi.hoisted(() => ({startDesktop:vi.fn(), disposeDesktop:vi.fn(), failPage:vi.fn()}));
vi.mock('../../app/src/main.js', () => ({createDesktopEntry: () => ({run:startDesktop,dispose:disposeDesktop})}));
vi.mock('../../app/src/ported/packages/client/web/src/boot-page.ts', () => ({
  BootPage: class {fail = failPage; dispose() {}},
}));

beforeEach(() => {
  vi.resetModules();
  vi.clearAllMocks();
  document.body.innerHTML = '<main id="root"></main>';
  vi.spyOn(console, 'error').mockImplementation(() => {});
});
afterEach(() => { window.dispatchEvent(new Event('pagehide')); vi.unstubAllGlobals(); vi.restoreAllMocks(); });

it('forwards the normal entry mount failure to native recovery and retains the primary document', async () => {
  const failed = vi.fn().mockResolvedValue();
  vi.stubGlobal('__DSH_BOOT_READY__',Promise.withResolvers());
  vi.stubGlobal('dshDesktopBoot', {failed,ready:async()=>({injections:[],streamBaseUrl:'http://127.0.0.1:3080'})});
  startDesktop.mockRejectedValueOnce(new Error('client mount failed'));
  await import('../../app/src/boot.js');
  await vi.waitFor(()=>expect(failed).toHaveBeenCalledWith('client mount failed'));
  expect(failPage).not.toHaveBeenCalled();
  expect(document.getElementById('root')).toBeTruthy();
});

it('reports a missing root before mounting and preserves the standalone boot page for ordinary failures', async () => {
  const failed = vi.fn().mockResolvedValue();
  vi.stubGlobal('__DSH_BOOT_READY__',Promise.withResolvers());
  vi.stubGlobal('dshDesktopBoot', {failed,ready:async()=>({injections:[],streamBaseUrl:'http://127.0.0.1:3080'})});
  document.body.replaceChildren();
  await import('../../app/src/boot.js');
  expect(startDesktop).not.toHaveBeenCalled();
  expect(failed).toHaveBeenCalledWith('web app: missing #root');
  window.dispatchEvent(new Event('pagehide'));
  vi.resetModules();
  vi.stubGlobal('dshDesktopBoot', undefined);
  document.body.innerHTML = '<main id="root"></main>';
  startDesktop.mockRejectedValueOnce('plain boot failure');
  await import('../../app/src/boot.js');
  await vi.waitFor(()=>expect(failPage).toHaveBeenCalledWith('plain boot failure'));
});

it('retains the entry in the back-forward cache and disposes it once on primary document departure',async () => {
  await import('../../app/src/boot.js');
  await vi.waitFor(()=>expect(startDesktop).toHaveBeenCalledOnce());
  const cached=new Event('pagehide');
  Object.defineProperty(cached,'persisted',{value:true});
  window.dispatchEvent(cached);
  expect(disposeDesktop).not.toHaveBeenCalled();
  window.dispatchEvent(new Event('pagehide'));
  window.dispatchEvent(new Event('pagehide'));
  expect(disposeDesktop).toHaveBeenCalledOnce();
});
