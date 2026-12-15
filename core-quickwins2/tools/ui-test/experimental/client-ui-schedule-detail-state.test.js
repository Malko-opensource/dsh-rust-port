// Port checks of the task detail's state beyond the original specs (Codex sched1 SHOULD-FIXes), the original components
// and their ports running the same steps side by side:
// - the detail resets its view, confirmation and retained row when the selected task changes, keyed by the task id as
//   the original's `[taskId]` effect is, so a layout update that hands the tab a new snapshot of the same navigation
//   keeps the view;
// - the device's time zone is sampled again when the relative clock refreshes the Tasks page or a task detail (the
//   original samples it on every render), so a zone change reaches the list's frequency line and the zone menu.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-schedule-detail-state.test.js
import {afterEach,expect,test,vi} from 'vitest';
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/node_modules/@testing-library/react',importOriginal=>import('./schedule-swap.js').then(m=>m.testing(importOriginal)));
import {ports} from './schedule-swap.js';
import {react} from './parity.js';

const {React}=await react();
const {act,cleanup,fireEvent,render,screen,within}=await import('../../../../dsh-rust-port-checks/original-841f76d/node_modules/@testing-library/react');
const runtime=await import('@dsh-original/packages/test-support/client-runtime/src/index.ts');
const {createEditorStore}=await import('@dsh-original/packages/client/ui-schedule/src/client/editor-store.ts');
const {TaskTabBindings}=await import('@dsh-original/packages/client/ui-schedule/src/client/task-tab-bindings.ts');
const {en}=await import('@dsh-original/packages/client/ui-schedule/src/client/task-manager-locales.ts');
const pages={original:(await import('@dsh-original/packages/client/ui-schedule/src/client/TaskManagerPage.tsx')).TaskManagerPage,
  port:(await ports['TaskManagerPage.tsx']()).TaskManagerPage};
const tabs={original:(await import('@dsh-original/packages/client/ui-schedule/src/client/ScheduleTaskTab.tsx')).ScheduleTaskTab,
  port:(await ports['ScheduleTaskTab.tsx']()).ScheduleTaskTab};

const SESSION='session-alpha';
const TAB={id:'tab1',kind:'scheduleTask',contentId:'sidebar://scheduleTask'};
const task={kind:'rrule',id:'task-detail',title:'Check metrics',prompt:'Check metrics',
  rrule:'DTSTART;TZID=UTC:20261001T093000\nRRULE:FREQ=MINUTELY;INTERVAL=5',scheduledAt:'2026-10-01T09:30:00.000Z',
  target:{kind:'session',sessionId:SESSION},involvedSessionIds:[SESSION],status:'active',
  createdAt:'2026-09-30T00:00:00.000Z',updatedAt:'2026-09-30T00:00:00.000Z'};
const sessions={ids:[SESSION],byId:{[SESSION]:{id:SESSION,displayTitle:SESSION,running:false,blank:false,updatedAt:0,retainedBy:{}}},phase:'ready',projectionsBySession:{}};
const workspaces={items:[],archivedSessionIds:[],pinnedSessionIds:[],state:'idle',phase:'ready',error:null};

afterEach(()=>{ vi.useRealTimers(); vi.restoreAllMocks(); });

/** The device's time zone as the runner reports it, from now on (the original specs' pinSystemZone, with this runner's vi). */
function pinSystemZone(timeZone) {
  vi.restoreAllMocks();
  const options=new Intl.DateTimeFormat().resolvedOptions();
  vi.spyOn(Intl.DateTimeFormat.prototype,'resolvedOptions').mockReturnValue({...options,timeZone});
}

const {rrule:_rrule,kind:_kind,...common}=task;
const weekly={...common,kind:'weekly',time:'09:30:00.000',timeZone:'UTC',weekdays:[1,5]};

/** Props of a task tab showing `record`, whose tab info `info()` reads. */
function tabProps(record,info) {
  const editor=createEditorStore().create();
  const catalog={records:[record],status:'ready',deleting:[],settled:true,readRequest:1,readSettled:1};
  return {useStore:runtime.bindSnapshotSelector(editor),actions:editor.actions,sessionId:SESSION,useTabInfo:()=>info(),
    useSessions:select=>select(sessions),useWorkspaces:select=>select(workspaces),useCatalog:select=>select(catalog),
    onDelete:async()=>'deleted',onRetry:async()=>{},onOpenSession:()=>{},
    hostActions:{edit:async()=>'saved',run:async()=>'queued',loadNewSessionInterval:async()=>7200},
    loadHistory:async({id})=>({ok:true,value:{id,records:[],earlierRecordsUnavailable:false,earlierRecordsPruned:false,retention:{days:30,records:200}}}),
    taskBindings:new TaskTabBindings(()=>[TAB.id]),t:runtime.makeTranslate(en)};
}

/** Show a UTC weekly task while the device is in UTC, move the device to Shanghai, and let one clock period pass. */
function zoneMove(mount,read) {
  vi.useFakeTimers({toFake:['setInterval','clearInterval']});
  pinSystemZone('UTC');
  mount();
  const steps=[['UTC',read()]];
  pinSystemZone('Asia/Shanghai');
  steps.push(['moved',read()]);
  act(()=>{ vi.advanceTimersByTime(30_000); });
  steps.push(['next period',read()]);
  cleanup();
  return steps;
}

test('the Tasks page names a rule zone the device left once its clock refreshes the list, as the original does',()=>{
  const run=Page=>zoneMove(()=>{
    const editor=createEditorStore().create();
    const catalog={records:[weekly],status:'ready',deleting:[],settled:true,readRequest:1,readSettled:1};
    const empty={ids:[],byId:{},phase:'ready',projectionsBySession:{}};
    render(React.createElement(Page,{useStore:runtime.bindSnapshotSelector(editor),actions:editor.actions,
      useCatalog:select=>select(catalog),useSessions:select=>select(empty),useWorkspaces:select=>select(workspaces),
      usePanelInfo:select=>select({activePanelId:null}),useSessionStatus:select=>select(new Map()),useSessionRetainInfo:()=>undefined,
      useResource:()=>{ throw new Error('The task manager does not load document resources'); },
      ...runtime.allowAllAccess,useContextMenu:runtime.contextMenuHook(),...runtime.responsiveHooks(),...runtime.themeHooks(),
      onDelete:async()=>'deleted',onRetry:async()=>{},onNewTask:()=>{},onUseRecommendation:()=>{},onClearEnded:async()=>{},
      onCreateTask:async()=>({created:'2099-01-01T00:00:00.000Z'}),onOpenSession:()=>{},
      loadHistory:async({id})=>({ok:true,value:{id,records:[],earlierRecordsUnavailable:true,earlierRecordsPruned:false,retention:{days:30,records:200}}}),
      hostActions:{edit:async()=>'saved',run:async()=>'queued',loadNewSessionInterval:async()=>7200},t:runtime.makeTranslate(en)}));
  },()=>screen.getByRole('button',{name:new RegExp(weekly.title)}).textContent.includes('UTC'));
  const expected=run(pages.original);
  expect(expected).toEqual([['UTC',false],['moved',false],['next period',true]]);
  expect(run(pages.port)).toEqual(expected);
});

test('a task detail stops marking a zone the device left as the system zone once its clock refreshes, as the original does',()=>{
  const navigation={address:TAB.contentId,params:{sessionId:SESSION,id:weekly.id},revision:1};
  const info={sidebar:{expanded:true,fullscreen:false},panel:{id:'pane-1',isFloating:false},
    tab:{...TAB,title:'',navigation,actions:{bindCommands:()=>()=>{},openResource:()=>{},openTab:()=>{},close:()=>{}}}};
  const run=Tab=>zoneMove(()=>{ render(React.createElement(Tab,tabProps(weekly,()=>info))); },
    ()=>screen.getByRole('complementary',{name:en['detail.label']}).textContent.includes(en['rule.zone.system']));
  const expected=run(tabs.original);
  expect(expected).toEqual([['UTC',true],['moved',true],['next period',false]]);
  expect(run(tabs.port)).toEqual(expected);
});

/** Open the records view, replace the tab's layout snapshot keeping its navigation, and report the selected view. */
function relayout(Tab) {
  const editor=createEditorStore().create();
  const catalog={records:[task],status:'ready',deleting:[],settled:true,readRequest:1,readSettled:1};
  const actions={bindCommands:()=>()=>{},openResource:()=>{},openTab:()=>{},close:()=>{}};
  const navigation={address:TAB.contentId,params:{sessionId:SESSION,id:task.id},revision:1};
  let info={sidebar:{expanded:true,fullscreen:false},panel:{id:'pane-1',isFloating:false},tab:{...TAB,title:'',navigation,actions}};
  const props={useStore:runtime.bindSnapshotSelector(editor),actions:editor.actions,sessionId:SESSION,useTabInfo:()=>info,
    useSessions:select=>select(sessions),useWorkspaces:select=>select(workspaces),useCatalog:select=>select(catalog),
    onDelete:async()=>'deleted',onRetry:async()=>{},onOpenSession:()=>{},
    hostActions:{edit:async()=>'saved',run:async()=>'queued',loadNewSessionInterval:async()=>7200},
    loadHistory:async({id})=>({ok:true,value:{id,records:[],earlierRecordsUnavailable:false,earlierRecordsPruned:false,retention:{days:30,records:200}}}),
    taskBindings:new TaskTabBindings(()=>[TAB.id]),t:runtime.makeTranslate(en)};
  const view=render(React.createElement(Tab,props));
  const selected=()=>within(screen.getByRole('complementary',{name:en['detail.label']})).getAllByRole('tab')
    .filter(tab=>tab.getAttribute('aria-selected')==='true').map(tab=>tab.textContent);
  const steps=[['mounted',selected()]];
  fireEvent.click(within(screen.getByRole('complementary',{name:en['detail.label']})).getByRole('tab',{name:en['detail.records']}));
  steps.push(['records',selected()]);
  info={...info,tab:{...info.tab}};
  view.rerender(React.createElement(Tab,{...props}));
  steps.push(['relayout',selected()]);
  cleanup();
  return steps;
}

test('a new layout snapshot of the same navigation keeps the detail view, as the original does',()=>{
  const expected=relayout(tabs.original);
  expect(expected).toEqual([['mounted',[en['detail.rule']]],['records',[en['detail.records']]],['relayout',[en['detail.records']]]]);
  expect(relayout(tabs.port)).toEqual(expected);
});
