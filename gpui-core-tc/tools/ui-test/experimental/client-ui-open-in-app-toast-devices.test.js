// Device table of the original open-toast spec ("announces successes only for mobile devices"), run on the port without
// module mocks. The swap runs cannot exercise it: the spec re-imports open-toast.tsx after vi.resetModules() for each
// device, and vitest keeps mocked modules across resetModules, so detection would stay cached from the first device.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-open-in-app-toast-devices.test.js
// Baseline (the original module): OPEN_IN_APP_ORIGINAL=1 npx vitest run ... (same file)
import {afterEach,expect,it,vi} from 'vitest';
const load=()=>process.env.OPEN_IN_APP_ORIGINAL==='1'
  ? import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/open-toast.tsx')
  : import('../../../app/src/experimental/ui-open-in-app/open-toast.js');
afterEach(()=>{vi.unstubAllGlobals();});
// Same rows and assertions as tests/open-toast.client.spec.tsx.
it.each([
  ['iPhone','iPhone','iPhone',5,390,true],
  ['Android','Android','Linux armv8l',5,390,true],
  ['desktop-mode iPad','Macintosh','MacIntel',5,1024,true],
  ['desktop browser','Macintosh','MacIntel',0,1280,false],
  ['narrow desktop browser','Macintosh','MacIntel',0,390,false],
  ['touch Windows desktop','Windows NT','Win32',10,1280,false],
  ['Electron desktop','Macintosh Electron','MacIntel',0,1280,false],
])('announces successes only for mobile devices: %s',async(_device,userAgent,platform,maxTouchPoints,width,mobile)=>{
  vi.resetModules();
  vi.stubGlobal('navigator',{userAgent,platform,maxTouchPoints});
  vi.stubGlobal('innerWidth',width);
  const {createOpenInAppToastSource}=await load();
  const source=createOpenInAppToastSource();
  const listener=vi.fn();
  const stop=source.hooks.toast.subscribe(listener);
  expect(source.hooks.toast.getSnapshot()).toBeNull();
  source.report({kind:'skipped'});
  expect(listener).not.toHaveBeenCalled();
  expect(source.hooks.toast.getSnapshot()).toBeNull();
  source.report({kind:'opened'});
  expect(source.hooks.toast.getSnapshot()).toEqual(mobile?{kind:'opened',seq:1}:null);
  source.report({kind:'revealed'});
  expect(source.hooks.toast.getSnapshot()).toEqual(mobile?{kind:'revealed',seq:2}:null);
  const previous=source.hooks.toast.getSnapshot();
  source.report({kind:'skipped'});
  expect(source.hooks.toast.getSnapshot()).toBe(previous);
  source.report({kind:'failed',failure:'openError'});
  expect(source.hooks.toast.getSnapshot()).toEqual({kind:'failed',failure:'openError',seq:mobile?3:1});
  source.report({kind:'failed',failure:'revealError'});
  expect(source.hooks.toast.getSnapshot()).toEqual({kind:'failed',failure:'revealError',seq:mobile?4:2});
  if(!mobile){
    source.report({kind:'opened'});
    expect(source.hooks.toast.getSnapshot()).toEqual({kind:'failed',failure:'revealError',seq:2});
  }
  source.dismiss();
  expect(source.hooks.toast.getSnapshot()).toBeNull();
  expect(listener).toHaveBeenCalledTimes(mobile?5:3);
  stop();
  source.report({kind:'failed',failure:'openError'});
  expect(listener).toHaveBeenCalledTimes(mobile?5:3);
});
