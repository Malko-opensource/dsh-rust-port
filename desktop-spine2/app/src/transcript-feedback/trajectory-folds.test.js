import {expect, it} from 'vitest';
import {tick} from 'svelte';
import {mockIPC, clearMocks} from '@tauri-apps/api/mocks';
import Transcript from '../SessionTranscript.svelte';
import Ledger from './TrajectoryLedger.svelte';
import {mountComponent} from '../../../tools/ui-test/mount.svelte.js';

// The nestedCallNodes in ui-trajectory/tests/views.client.spec.tsx exercise
// sibling tools and two levels of live descendants under one settled call.
const tool = (callId, name) => ({kind:'tool-call', callId, name, argsRaw:'{}'});
const child = (callId, name, parentCallId, time, subCalls = []) => ({
  phase:'start', callId, name, argsRaw:'{}', parentCallId, turn:1, step:1, time, subCalls,
});
const result = (seq, callId, name, time, subCalls) => ({
  kind:'tool-result', seq, time, callId, name, call:{name, argsRaw:'{}'},
  callTime:2100, content:[], isError:false, subCalls,
});
const eventNodes = [
  {kind:'user', seq:1, time:1000, content:[], source:null},
  {kind:'assistant', seq:2, time:2000, turn:1, step:1, blocks:[
    {kind:'text', text:'parent assistant'}, tool('root','run_code'), tool('sibling','write'),
  ]},
  result(3, 'root', 'run_code', 4000, [
    child('first-child','bash','root',2200),
    child('child','read','root',2300,[child('grandchild','grep','child',2400)]),
  ]),
  result(4,'sibling','write',5000,[]),
];
const snapshot = {eventNodes, requests:[], runningCalls:[], systemPrompts:[], partial:null};

it.runIf(process.platform === 'win32')('preserves nested folds, searches hidden rows and reveals a delayed inspected descendant once', async () => {
  const root = document.body.appendChild(document.createElement('div'));
  const applied = [];
  let view;
  const summary = kind => root.querySelector('[data-collapsed-summary="' + kind + '"]');
  const rows = kind => [...root.querySelectorAll('.ledger [data-kind="' + kind + '"]')];
  async function click(button) {
    expect(button).toBeTruthy();
    button.click();
    await tick();
  }
  async function toolbar(name) {
    await click(root.querySelector('[role="toolbar"] [aria-label="' + name + '"]'));
  }
  async function search(query) {
    const field = root.querySelector('input[type="search"]');
    field.value = query;
    field.dispatchEvent(new Event('input', {bubbles:true}));
    await tick();
  }
  try {
    view = mountComponent(Ledger, root, {language:'en', snapshot, onCallApplied(focus) {
      applied.push(focus);
      queueMicrotask(() => view.update({callFocus:undefined}));
    }});
    expect(rows('subtool')).toHaveLength(3);
    await toolbar('Collapse subcalls');
    expect(summary('tool').textContent).toBe('…3 tool calls · bash, read, grep');
    expect(rows('tool')).toHaveLength(2);
    expect(rows('subtool')).toHaveLength(0);
    await search('bash');
    expect(rows('subtool')).toHaveLength(1);
    expect(summary('tool')).toBeNull();
    await search('');
    expect(summary('tool')).toBeTruthy();
    await toolbar('Collapse calls');
    await toolbar('Collapse turns');
    expect(rows('user')).toHaveLength(1);
    await click(summary('turn'));
    expect(summary('assistant').textContent).toContain('5 tool calls');
    await click(summary('assistant'));
    expect(summary('tool')).toBeTruthy();
    await toolbar('Collapse calls');
    await toolbar('Collapse turns');

    // Hide the target from the resident snapshot. Receiving its page applies
    // the same pending handoff through the turn, assistant and tool folds.
    view.update({snapshot:{...snapshot,eventNodes:eventNodes.slice(0, 2)}, callFocus:{callId:'grandchild'}});
    expect(applied).toHaveLength(0);
    view.update({snapshot});
    await tick();
    expect(applied).toEqual([{callId:'grandchild'}]);
    expect(root.querySelector('[data-collapsed-summary]')).toBeNull();
    expect(root.querySelector('.ledger [data-kind=subtool][aria-pressed=true]')).toBe(rows('subtool').at(-1));
    const detail = label => [...root.querySelectorAll('aside button')].find(button => button.textContent.trim() === label);
    await click(detail('Tool Call'));
    expect(root.querySelector('.ledger [data-kind=tool][aria-pressed=true]')).toBe(rows('tool')[0]);
    await click(detail('Assistant Message'));
    expect(root.querySelector('.ledger [data-kind=message][aria-pressed=true]')).toBeTruthy();
    const children = root.querySelectorAll('aside [title="Open tool call summary"]');
    expect(children).toHaveLength(2);
    await click(children[1]);
    expect(root.querySelector('.ledger [data-kind=tool][aria-pressed=true]')).toBe(rows('tool')[1]);
    expect(applied).toHaveLength(1);
  } finally {
    await view?.destroy();
    root.remove();
  }
});

it.runIf(process.platform === 'win32')('opens the inspected chat call in its session trajectory, including on repeat after folding it', async () => {
  const coords = {turn:1,step:1};
  const at = (seq,type,data,extra) => ({type:'event',event:{seq,time:1000+seq,type,data,...extra}});
  const records = [
    at(1,'turn/start',{turn:1}), at(2,'step/start',coords),
    at(3,'assistant/message',{...coords,stream:[],message:{id:'assistant',role:'assistant',
      source:{kind:'model',provider:'fixture',model:'test'},content:[
        {type:'text',text:'Inspect this call'},
        {type:'tool-call',id:'root',name:'read',arguments:'{"path":"example.txt"}'},
      ]}},{surfaceOp:'append'}),
    at(4,'step/end',coords), at(5,'turn/end',{turn:1,reason:{kind:'completed'}}),
  ];
  mockIPC((command) => {
    if (command === 'open_session_history') return 88;
    if (command === 'close_session_history') return;
    if (command === 'session_turn_outline') return '[]';
    if (command === 'session_output_next') return 'null';
    if (command === 'session_history_page') return JSON.stringify({records,cursor:5,hasMore:false});
    throw Error(command);
  });
  const root = document.body.appendChild(document.createElement('div'));
  const panel = () => root.querySelector('[role="tabpanel"]:not([hidden])');
  const inspect = () => [...panel().querySelectorAll('article button')].find(button => button.textContent.trim() === 'Inspect');
  let view;
  try {
    view = mountComponent(Transcript, root, {workspaceId:'w',sessionId:'s',title:'Transcript',language:'en',
      base:{close:'Close',retry:'Retry'},onClose(){}});
    await expect.poll(inspect).toBeTruthy();
    inspect().click();
    await expect.poll(() => panel().querySelector('.ledger [data-kind=tool][aria-pressed=true]')?.textContent).toContain('read');
    panel().querySelector('[aria-label="Collapse calls"]').click();
    await expect.poll(() => panel().querySelector('[data-collapsed-summary=assistant]')).toBeTruthy();
    [...root.querySelectorAll('[role=tab]')].find(tab => tab.textContent === 'Chat').click();
    await expect.poll(inspect).toBeTruthy();
    inspect().click();
    await expect.poll(() => panel().querySelector('.ledger [data-kind=tool][aria-pressed=true]')?.textContent).toContain('example.txt');
    expect(panel().querySelector('[data-collapsed-summary]')).toBeNull();
  } finally {
    await view?.destroy();
    root.remove();
    clearMocks();
  }
});
