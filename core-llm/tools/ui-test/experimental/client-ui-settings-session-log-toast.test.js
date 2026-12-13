// Port check of the Session-log save notice beyond the original specs: a repeated outcome shows a new toast, so its hold
// restarts; the finished toast dismisses the notice; only a saved outcome carries the success icon. The original
// UploadToast and its port run the same steps side by side, over the original UploadPreference. (Each write clears the
// notice before its outcome, so the toast's sequence key is not observable through UploadPreference; it is kept as the
// original keys it.)
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-settings-session-log-toast.test.js
import {afterEach,expect,test,vi} from 'vitest';
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/node_modules/@testing-library/react',importOriginal=>import('./session-log-swap.js').then(m=>m.testing(importOriginal)));
import {ports} from './session-log-swap.js';
import {react} from './parity.js';

const {React}=await react();
const {act,cleanup,render,screen}=await import('../../../../dsh-rust-port-checks/original-841f76d/node_modules/@testing-library/react');
const runtime=await import('@dsh-original/packages/test-support/client-runtime/src/index.ts');
const {UploadPreference}=await import('@dsh-original/packages/client/ui-settings-session-log/src/client/upload-preference.ts');
const {en}=await import('@dsh-original/packages/client/ui-settings-session-log/src/client/locales.ts');
const toasts={original:(await import('@dsh-original/packages/client/ui-settings-session-log/src/client/UploadRow.tsx')).UploadToast,
  port:(await ports['UploadRow.tsx']()).UploadToast};

afterEach(()=>{ cleanup(); vi.useRealTimers(); });

/** Fail two saves 2.5 s apart, then let time pass; return whether the failure notice shows and the notice state. */
async function repeatedFailure(Toast) {
  vi.useFakeTimers({toFake:['setTimeout','clearTimeout']});
  const preference=new UploadPreference({set:async()=>false});
  render(React.createElement(Toast,{useMutation:runtime.bindSnapshotSelector(preference.state),dismiss:()=>preference.dismiss(),t:key=>en[key]}));
  const steps=[];
  const shown=label=>steps.push([label,screen.queryByText(en.failed)!==null,preference.state.getSnapshot().notice]);
  await act(()=>preference.setEnabled(true)); shown('failed');
  act(()=>{ vi.advanceTimersByTime(2500); }); shown('2.5 s');
  await act(()=>preference.setEnabled(true)); shown('failed again');
  act(()=>{ vi.advanceTimersByTime(1500); }); shown('4 s');
  act(()=>{ vi.advanceTimersByTime(5000); }); shown('9 s');
  cleanup();
  return steps;
}

test('a repeated save failure restarts the notice and the finished notice is dismissed, as in the original',async()=>{
  const expected=await repeatedFailure(toasts.original);
  expect(expected).toEqual([['failed',true,'failed'],['2.5 s',true,'failed'],['failed again',true,'failed'],['4 s',true,'failed'],['9 s',false,null]]);
  expect(await repeatedFailure(toasts.port)).toEqual(expected);
});

/** Save, then fail; return whether each notice's toast carries an icon. */
async function outcomeIcons(Toast) {
  let accept=true;
  const preference=new UploadPreference({set:async()=>accept});
  render(React.createElement(Toast,{useMutation:runtime.bindSnapshotSelector(preference.state),dismiss:()=>preference.dismiss(),t:key=>en[key]}));
  const icon=text=>screen.getByText(text).closest('[role]')?.querySelector('svg')!==null;
  await act(()=>preference.setEnabled(true));
  const saved=icon(en.saved);
  accept=false;
  await act(()=>preference.setEnabled(true));
  const failed=icon(en.failed);
  cleanup();
  return {saved,failed};
}

test('only a saved outcome shows the success icon, as in the original',async()=>{
  const expected=await outcomeIcons(toasts.original);
  expect(expected).toEqual({saved:true,failed:false});
  expect(await outcomeIcons(toasts.port)).toEqual(expected);
});
