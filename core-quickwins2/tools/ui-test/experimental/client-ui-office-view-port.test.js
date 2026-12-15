// @vitest-environment jsdom
// Port check of the client-ui-office-frame-forwarding View beyond the original specs: scenarios a review found the
// specs leave open, run with the original package's own fixture (tests/helpers/office-view.client.tsx) over the ports
// (office-swap.js). Each scenario states the original's behaviour; OFFICE_ORIGINAL=1 runs it against the originals.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-office-view-port.test.js
import {afterEach,expect,test,vi} from 'vitest';
// Every original module the specs reach, replaced by its port (office-swap.js); OFFICE_ORIGINAL=1 keeps the originals.
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/View.tsx',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/View.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/DocumentSurface.tsx',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/DocumentSurface.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/Preview.tsx',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/Preview.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/RetainedViews.tsx',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/RetainedViews.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/SheetTabs.tsx',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/SheetTabs.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/PresentationAction.tsx',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/PresentationAction.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/service.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/service.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/mount.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/mount.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/primitives/use-floating-toolbar.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/primitives/use-floating-toolbar.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/useOfficeSelection.tsx',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/useOfficeSelection.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/usePreviewInteraction.tsx',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/usePreviewInteraction.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/connection.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/connection.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/frame-forwarding.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/frame-forwarding.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/content-view.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/content-view.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/pages.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/pages.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/presentation-store.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/presentation-store.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/progressive.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/progressive.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/retained-views.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/retained-views.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/selection.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/selection.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/viewport-renderer.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/viewport-renderer.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/zoom.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/zoom.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/render-limits.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('render-limits.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/fullscreen.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/fullscreen.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/headers.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/headers.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/input.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/input.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/touch-selection.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/touch-selection.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/locales.ts',importOriginal=>import('./office-swap.js').then(m=>m.swap('client/locales.ts',importOriginal)));
// The ported CSS modules hash their classes by path; the specs select by the original's classes, from the same CSS.
vi.mock('../../../app/src/ported/packages/experimental/client-ui-office-frame-forwarding/src/client/Editor.module.css',()=>import('./office-swap.js').then(m=>m.originalCss('Editor.module.css')));
vi.mock('../../../app/src/ported/packages/experimental/client-ui-office-frame-forwarding/src/client/Selection.module.css',()=>import('./office-swap.js').then(m=>m.originalCss('Selection.module.css')));
vi.mock('../../../app/src/ported/packages/experimental/client-ui-office-frame-forwarding/src/client/SheetTabs.module.css',()=>import('./office-swap.js').then(m=>m.originalCss('SheetTabs.module.css')));
vi.mock('../../../app/src/ported/packages/experimental/client-ui-office-frame-forwarding/src/client/primitives/FileToolbar.module.css',()=>import('./office-swap.js').then(m=>m.originalCss('primitives/FileToolbar.module.css')));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/node_modules/@testing-library/react',importOriginal=>import('./office-swap.js').then(m=>m.testing(importOriginal)));

await import('../../../../dsh-rust-port-checks/original-841f76d/scripts/test-dom-environment.ts');
const O='../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/';
const {officeViewFixture}=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/tests/helpers/office-view.client.tsx');
const {ViewportRenderer}=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/viewport-renderer.ts');
const {en}=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/locales.ts');
const {act,fireEvent,screen}=await import('../../../../dsh-rust-port-checks/original-841f76d/node_modules/@testing-library/react');
afterEach(()=>{vi.restoreAllMocks();});

test('unmounting a live view releases its document only after the native display has stopped',async()=>{
  const stopped=Promise.withResolvers();
  const f=officeViewFixture('text');
  try {
    await f.flush();
    expect(f.remote.open).toHaveBeenCalledOnce();
    const stop=vi.spyOn(ViewportRenderer.prototype,'stop').mockImplementation(()=>stopped.promise);
    f.view.unmount();
    await f.flush();
    expect(stop).toHaveBeenCalled();
    expect(f.remote.release).not.toHaveBeenCalled();
    await act(async()=>{stopped.resolve(undefined);});
    await f.flush();
    expect(f.remote.release).toHaveBeenCalledExactlyOnceWith('doc');
  } finally { stopped.resolve(undefined); await f.close(); }
});

test('two pause clicks before the first acknowledgement both commit the requested pause',async()=>{
  const acknowledged=Promise.withResolvers();
  const f=officeViewFixture('presentation');
  try {
    await f.flush();
    await f.play();
    const original=f.remote.presentation.getMockImplementation();
    f.remote.presentation.mockImplementation(async(id,control)=>{
      if(control.action==='pause') await acknowledged.promise;
      return original(id,control);
    });
    const pause=screen.getByRole('button',{name:en.pause});
    fireEvent.click(pause);
    fireEvent.click(pause);
    await act(async()=>{acknowledged.resolve(undefined);});
    await f.flush();
    const pauses=f.remote.presentation.mock.calls.filter(([,control])=>control.action==='pause').map(([,control])=>control.paused);
    expect(pauses.length).toBeGreaterThanOrEqual(1);
    expect(pauses.every(value=>value===true)).toBe(true);
    expect(screen.getByRole('button',{name:en.resume})).toBeDefined();
    expect(screen.queryByRole('button',{name:en.pause})).toBeNull();
  } finally { acknowledged.resolve(undefined); await f.close(); }
});

test('an open in flight reports to the onLoaded of the render that started it, and a new callback does not reopen',async()=>{
  const opened=Promise.withResolvers();
  const first=vi.fn(),second=vi.fn();
  const f=officeViewFixture('text',false,({remote,props})=>{
    const open=remote.open;
    // The open reply streams its progress; it starts once `opened` resolves.
    remote.open=vi.fn((...args)=>(async function*(){await opened.promise;yield* open(...args);})());
    props.onLoaded=first;
  });
  try {
    await act(async()=>{await Promise.resolve();});
    f.props.onLoaded=second;
    f.rerender();
    await act(async()=>{opened.resolve(undefined);});
    await f.flush();
    expect(f.remote.open).toHaveBeenCalledOnce();
    expect(first).toHaveBeenCalledExactlyOnceWith('v1');
    expect(second).not.toHaveBeenCalled();
    expect(f.onFailure).not.toHaveBeenCalled();
  } finally { opened.resolve(undefined); await f.close(); }
});

// The style-mutations spec covers this after an assertion that fails under jsdom for the original as well (clipPath
// serialization), so its later steps never run; here the clip writes are counted instead.
test('new document geometry without a part change refreshes the page clip once',async()=>{
  const {default:css}=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/Editor.module.css');
  const f=officeViewFixture('text');
  try {
    await f.flush();
    const previews=f.area().firstElementChild.querySelector(`.${css.pagePreviews}`);
    const clip=vi.spyOn(previews.style,'clipPath','set');
    await act(async()=>{
      f.setInfo({...f.opened.info,rectangles:'0,0,12000,18000;0,18600,12000,18000'});
      f.connection.dispatch({documentId:f.opened.documentId,event:{kind:'callback',type:13,payload:''}});
    });
    await f.flush();
    expect(clip).toHaveBeenCalledTimes(1);
    expect(f.remote.open).toHaveBeenCalledOnce();
  } finally { await f.close(); }
});
