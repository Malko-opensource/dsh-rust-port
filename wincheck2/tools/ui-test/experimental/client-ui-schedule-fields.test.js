// Port check of the schedule UI's controlled text fields beyond the original specs (Codex sched1 SHOULD-FIX): after the
// owner resets a field, an edit back to the text last reported still reports and stays, as React's controlled input
// does. The original components and their ports (the task name in TaskEditorFields, the Tasks page search) run the same
// steps side by side.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-schedule-fields.test.js
import {expect,test,vi} from 'vitest';
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/node_modules/@testing-library/react',importOriginal=>import('./schedule-swap.js').then(m=>m.testing(importOriginal)));
import {ports} from './schedule-swap.js';
import {react} from './parity.js';
import {svelteInReact} from './office-bridge.svelte.js';

const {React}=await react();
const {act,cleanup,fireEvent,render,screen}=await import('../../../../dsh-rust-port-checks/original-841f76d/node_modules/@testing-library/react');
const original=await import('@dsh-original/packages/client/ui-schedule/src/client/TaskEditorFields.tsx');
const {en}=await import('@dsh-original/packages/client/ui-schedule/src/client/task-manager-locales.ts');
const t=(key,params={})=>en[key].replace(/\{(\w+)\}/g,(_,name)=>String(params[name]));
const editors={original:original.TaskEditorFields,port:(await ports['TaskEditorFields.tsx']()).TaskEditorFields};
const pages={original:(await import('@dsh-original/packages/client/ui-schedule/src/client/TaskManagerPage.tsx')).TaskManagerPage,
  port:(await ports['TaskManagerPage.tsx']()).TaskManagerPage};
const steppers={original:(await import('@dsh-original/packages/client/ui-schedule/src/client/TaskRuleControls.tsx')).RuleStepper,
  port:await svelteInReact((await import('../../../app/src/experimental/ui-schedule/RuleStepper.svelte')).default,'RuleStepper')};
const runtime=await import('@dsh-original/packages/test-support/client-runtime/src/index.ts');
const {createEditorStore}=await import('@dsh-original/packages/client/ui-schedule/src/client/editor-store.ts');

/** Run the edit, reset, edit-again steps on one editor; return what its owner was told and what the field showed. */
function resetAndRetype(Fields) {
  const initial=original.newTaskDraft();
  const projects=original.projectChoices([],'Ungrouped');
  const steps=[];
  let reset;
  function Owner() {
    const [draft,setDraft]=React.useState(initial);
    reset=()=>setDraft(initial);
    return React.createElement(Fields,{draft,projects,disabled:false,held:false,t,onChange:next=>{steps.push(['report',next.title]);setDraft(next);}});
  }
  render(React.createElement(Owner));
  const field=screen.getByPlaceholderText(en['detail.namePlaceholder']);
  const shown=label=>steps.push([label,field.value]);
  fireEvent.change(field,{target:{value:'Report'}}); shown('changed');
  act(()=>reset()); shown('reset');
  fireEvent.change(field,{target:{value:'Report'}}); shown('changed again');
  act(()=>reset()); shown('reset again');
  fireEvent.input(field,{target:{value:'Report'}}); shown('typed');
  cleanup();
  return steps;
}

test('the name field reports an edit back to its last reported text after a reset, as the original does',()=>{
  const expected=resetAndRetype(editors.original);
  expect(expected).toEqual([['report','Report'],['changed','Report'],['reset',''],['report','Report'],['changed again','Report'],
    ['reset again',''],['report','Report'],['typed','Report']]);
  expect(resetAndRetype(editors.port)).toEqual(expected);
});

/** Run search, clear, search-again steps on one Tasks page; return what its search field showed after each. */
function clearAndResearch(Page) {
  const editor=createEditorStore().create();
  const catalog={records:[],status:'ready',deleting:[],settled:true,readRequest:0,readSettled:0};
  const sessions={order:[],byId:{},phase:'ready',projectionsBySession:{}};
  const workspaces={items:[],archivedSessionIds:[],pinnedSessionIds:[],state:'idle',phase:'ready',error:null};
  const props={
    useStore:runtime.bindSnapshotSelector(editor),actions:editor.actions,
    useCatalog:select=>select(catalog),useSessions:select=>select(sessions),useWorkspaces:select=>select(workspaces),
    usePanelInfo:select=>select({activePanelId:null}),useSessionStatus:select=>select(new Map()),useSessionRetainInfo:()=>undefined,
    useResource:()=>{ throw new Error('The task manager does not load document resources'); },
    ...runtime.allowAllAccess,useContextMenu:runtime.contextMenuHook(),...runtime.responsiveHooks(),...runtime.themeHooks(),
    onDelete:async()=>'deleted',onRetry:async()=>{},onNewTask:()=>{},onUseRecommendation:()=>{},onClearEnded:async()=>{},
    onCreateTask:async()=>({created:'2099-01-01T00:00:00.000Z'}),onOpenSession:()=>{},
    loadHistory:async({id})=>({ok:true,value:{id,records:[],earlierRecordsUnavailable:true,earlierRecordsPruned:false,retention:{days:30,records:200}}}),
    hostActions:{edit:async()=>'saved',run:async()=>'queued',loadNewSessionInterval:async()=>7200},
    t:runtime.makeTranslate(en),
  };
  render(React.createElement(Page,props));
  const field=screen.getByRole('searchbox',{name:en['search.label']});
  const steps=[];
  const shown=label=>steps.push([label,field.value]);
  fireEvent.change(field,{target:{value:'daily'}}); shown('searched');
  fireEvent.click(screen.getByRole('button',{name:en['search.clear']})); shown('cleared');
  fireEvent.change(field,{target:{value:'daily'}}); shown('searched again');
  fireEvent.click(screen.getByRole('button',{name:en['search.clear']})); shown('cleared again');
  fireEvent.input(field,{target:{value:'daily'}}); shown('typed');
  cleanup();
  return steps;
}

test('the Tasks page search reports a search back to its last text after a clear, as the original does',()=>{
  const expected=clearAndResearch(pages.original);
  expect(expected).toEqual([['searched','daily'],['cleared',''],['searched again','daily'],['cleared again',''],['typed','daily']]);
  expect(clearAndResearch(pages.port)).toEqual(expected);
});

/** Edit a focused stepper from 1 to 2 and blur it; return its value, value attribute and reset value after each step. */
function focusedEdit(Stepper) {
  function Owner() {
    const [value,setValue]=React.useState(1);
    return React.createElement(Stepper,{id:'interval',min:1,max:99,value,disabled:false,increaseLabel:'More',decreaseLabel:'Less',onChange:setValue});
  }
  render(React.createElement(Owner));
  const field=screen.getByRole('spinbutton');
  const steps=[];
  const shown=label=>steps.push([label,field.value,field.getAttribute('value'),field.defaultValue]);
  act(()=>field.focus()); shown('focused');
  fireEvent.change(field,{target:{value:'2'}}); shown('edited');
  act(()=>field.blur()); fireEvent.blur(field); shown('blurred');
  cleanup();
  return steps;
}

test('a focused number stepper keeps its value attribute as the original does through an edit and blur',()=>{
  const expected=focusedEdit(steppers.original);
  expect(focusedEdit(steppers.port)).toEqual(expected);
});
