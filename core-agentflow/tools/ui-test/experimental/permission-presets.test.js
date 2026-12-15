// Parity: original ui-permission-presets components (React) vs the Svelte port in app/src/permission-presets.
// Replays the cases of the original's permission-select.client.spec.tsx (9) and permission-presets-row.client.spec.tsx
// (4), which render React through @testing-library and therefore cannot run against the port in place: each case runs
// on both frameworks with the same props and the same steps; the normalized DOM (portaled menu and dialogs included)
// and the recorded calls must be equal after every step, and the spec's own assertions are checked on the port.
import {afterEach,beforeEach,expect,it,vi} from 'vitest';
import {both,observe,run as render,store} from './experimental-ui-kit.js';
import {stubBrowserApis} from './client-ui-voice-input-helpers.js';
import {allByRole,byRole,clickOn,deferred,keyOn,pointerDownOutside,run,sameRecords,settle} from './permission-presets-kit.js';
import {PermissionSelect as OriginalSelect} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-permission-presets/src/client/PermissionSelect.tsx';
import {PermissionRow as OriginalRow} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-permission-presets/src/client/PermissionRow.tsx';
import {SettingsDescribeMirror} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-settings/src/client/settings-mirror.ts';
import {RemoteError} from '../../../../dsh-rust-port-checks/original-841f76d/packages/test-support/client-runtime/src/index.ts';
import {PermissionPresetSettingsController as OriginalController} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-permission-presets/src/client/settings-store.ts';
import {PermissionPresetSettingsController} from '../../../app/src/client-modules/packages/client/ui-permission-presets/src/client/settings-store.js';
import {accessZh,zh} from '../../../app/src/ported/packages/client/ui-permission-presets/src/client/locales.ts';
import PermissionSelect from '../../../app/src/permission-presets/PermissionSelect.svelte';
import PermissionRow from '../../../app/src/permission-presets/PermissionRow.svelte';

beforeEach(()=>{stubBrowserApis(vi);});
afterEach(()=>{document.body.replaceChildren();vi.unstubAllGlobals();});
const same=records=>sameRecords(expect,records);
const interpolate=dict=>(key,params)=>{
  const template=dict[key] ?? key;
  return params ? template.replace(/\{(\w+)\}/g,(m,name)=>name in params?String(params[name]):m) : template;
};

// ---- PermissionSelect (permission-select.client.spec.tsx) ----
const CATALOG={
  defaultPreset:'read-only',defaultOptions:[{value:'read-only',name:'read-only'},{value:'workspace-write',name:'workspace-write'},{value:'danger-full-access',name:'danger-full-access'}],
  options:[
    {value:'read-only',name:'read-only'},
    {value:'workspace-write',name:'workspace-write'},
    {value:'danger-full-access',name:'danger-full-access'},
    {value:'auto',name:'Auto review',description:'Host English Auto description'},
  ],
};
const t=interpolate(accessZh);
const trigger=()=>byRole('button',/^访问模式/);
const item=name=>()=>byRole('menuitem',name);
const button=name=>()=>byRole('button',name);
const checkbox=()=>byRole('checkbox');

/** Both frameworks over fresh sources; `select` answers from `answer(framework)` and logs its argument. */
function selectCase(options={},answer=()=>Promise.resolve(true)) {
  const sources={};
  const props=(framework,log,React)=>{
    const selection=store({value:'selection' in options ? options.selection : {currentValue:'workspace-write'}});
    const catalog=store({value:options.catalog===undefined ? CATALOG : options.catalog});
    sources[framework]={selection,catalog};
    const projection=observe(selection,framework,React);
    return {
      locked:options.locked ?? false,
      useProjection:(_key,selector)=>projection(state=>(selector ?? (value=>value))(state.value)),
      usePermissionCatalog:observe(catalog,framework,React),
      select:preset=>{log.push(['select',preset]);return answer(framework);},
      t,
    };
  };
  const source=name=>framework=>sources[framework][name];
  return {props,selection:source('selection'),catalog:source('catalog')};
}
const setSource=(get,value)=>async({dispatch,framework})=>{dispatch(()=>get(framework).set(value));};
const lastPortRecord=result=>result[1].at(-1);

it('PermissionSelect renders only when both the Session selection and process catalog exist',async()=>{
  for(const options of [{selection:undefined},{catalog:null}]) {
    const [expected]=same(await both(OriginalSelect,PermissionSelect,selectCase(options).props));
    expect(expected.at(-1)).toMatchObject({root:[],portals:[]});
  }
});

it('PermissionSelect renders process options and submits an ordinary choice optimistically',async()=>{
  const pending={};
  const c=selectCase({selection:{currentValue:'read-only'}},framework=>(pending[framework]=deferred()).promise);
  const checks=[];
  const result=same(await both(OriginalSelect,PermissionSelect,c.props,[
    ['trigger',run(()=>{checks.push(trigger().textContent,[...trigger().querySelectorAll('svg')].every(icon=>icon.closest('[aria-hidden="true"]')!==null));})],
    ['open',clickOn(trigger)],
    ['items',run(()=>{checks.push(allByRole('menuitem').map(element=>element.textContent));})],
    ['choose',clickOn(item('工作区内修改'))],
    ['optimistic',run(()=>{checks.push(trigger().textContent,trigger().disabled);})],
    ['resolve',async({framework})=>{pending[framework].resolve(true);}],
    ['settled',settle()],
    ['enabled',run(()=>{checks.push(trigger().disabled);})],
  ]));
  expect(lastPortRecord(result).log).toEqual([['select','workspace-write']]);
  expect(checks.slice(checks.length/2)).toEqual(['仅可查看',true,['仅可查看','工作区内修改','完全权限','自动审查EXP'],'工作区内修改',true,false]);
  expect(checks.slice(0,checks.length/2)).toEqual(checks.slice(checks.length/2));
});

it('PermissionSelect preserves host labels and ignores the already-current row',async()=>{
  const catalog={...CATALOG,options:[
    {value:'workspace-write',name:'Project Files'},{value:'danger-full-access',name:'Operator Mode'},
    {value:'custom-mode',name:'custom-mode'},{value:'__proto__',name:'__proto__'},
  ]};
  const seen=[];
  const result=same(await both(OriginalSelect,PermissionSelect,selectCase({catalog}).props,[
    ['open',clickOn(trigger)],
    ['items',run(()=>{seen.push(trigger().textContent,allByRole('menuitem').map(element=>element.textContent));})],
    ['current',clickOn(item('Project Files'))],
  ]));
  expect(seen.slice(2)).toEqual(['Project Files',['Project Files','Operator Mode','Custom Mode','__proto__']]);
  expect(lastPortRecord(result).log).toEqual([]);
});

it('PermissionSelect closes an open menu on an outside pointer',async()=>{
  const counts=[];
  same(await both(OriginalSelect,PermissionSelect,selectCase().props,[
    ['open',clickOn(trigger)],['count',run(()=>{counts.push(allByRole('menuitem').length);})],
    ['outside',pointerDownOutside],['closed',run(()=>{counts.push(allByRole('menuitem').length);})],
  ]));
  expect(counts).toEqual([4,0,4,0]);
});

it('PermissionSelect requires and resets explicit acknowledgement for Full access',async()=>{
  const seen=[];
  const open=[['open',clickOn(trigger)],['full',clickOn(item('完全权限'))]];
  const result=same(await both(OriginalSelect,PermissionSelect,selectCase().props,[
    ...open,
    ['gate',run(()=>{seen.push(byRole('button','启用完全权限').disabled);})],
    ['acknowledge',clickOn(()=>byRole('checkbox','我已了解风险，并愿意继续'))],
    ['cancel',clickOn(button('取消'))],
    ...open.map(([label,step])=>['re'+label,step]),
    ['reset',run(()=>{seen.push(checkbox().checked);})],
    ['acknowledge again',clickOn(checkbox)],
    ['enable',clickOn(button('启用完全权限'))],
    ['settled',settle()],
  ]));
  expect(seen).toEqual([true,false,true,false]);
  expect(lastPortRecord(result).log).toEqual([['select','danger-full-access']]);
});

it('PermissionSelect marks Auto experimental and uses the current-session risk copy',async()=>{
  const c=selectCase();
  const seen=[];
  const result=same(await both(OriginalSelect,PermissionSelect,c.props,[
    ['open',clickOn(trigger)],
    ['glyph',run(()=>{
      const glyph=item('自动审查 EXP')().querySelector('svg[aria-hidden="true"]');
      seen.push(glyph!==null,glyph.innerHTML!==item('完全权限')().querySelector('svg').innerHTML);
    })],
    ['auto',clickOn(item('自动审查 EXP'))],
    ['dialog',run(()=>{const dialog=byRole('dialog','确认启用自动审查（实验）？');seen.push(dialog.textContent.includes('不使用沙箱'),dialog.textContent.includes('误放行或误拒绝'));})],
    ['acknowledge',clickOn(()=>byRole('checkbox','我已了解这些风险，并愿意继续'))],
    ['enable',clickOn(button('启用自动审查'))],
    ['projection',setSource(c.selection,{value:{currentValue:'auto'}})],
    ['settled',settle()],
    ['trigger',run(()=>{seen.push(trigger().getAttribute('aria-label'),trigger().textContent,trigger().querySelectorAll('svg[aria-hidden="true"]').length,trigger().getAttribute('title'));})],
  ]));
  expect(seen.slice(seen.length/2)).toEqual([true,true,true,true,'访问模式，当前：自动审查','自动审查',2,'无沙箱运行；每次原生工具调用和 PTC 内层调用前由同一模型进行实验性审查。']);
  expect(lastPortRecord(result).log).toEqual([['select','auto']]);
});

it('PermissionSelect revokes open UI when locked or either source disappears',async()=>{
  const seen=[];
  same(await both(OriginalSelect,PermissionSelect,selectCase().props,[
    ['open',clickOn(trigger)],['full',clickOn(item('完全权限'))],
    ['lock',async({update,dispatch})=>{dispatch(()=>update({locked:true}));}],
    ['locked',run(()=>{seen.push(allByRole('dialog').length,trigger().disabled);})],
  ]));
  for(const name of ['catalog','selection']) {
    const c=selectCase();
    const [expected]=same(await both(OriginalSelect,PermissionSelect,c.props,[
      ['open',clickOn(trigger)],
      ['vanish',setSource(c[name],name==='catalog' ? {value:null} : {value:undefined})],
    ]));
    expect(expected.at(-1)).toMatchObject({root:[],portals:[]});
  }
  expect(seen).toEqual([0,true,0,true]);
});

it('PermissionSelect revokes Auto confirmation and its optimistic label when the catalog withdraws it',async()=>{
  const pending={};
  const c=selectCase({},framework=>(pending[framework]=deferred()).promise);
  const withoutAuto={...CATALOG,options:CATALOG.options.filter(option=>option.value!=='auto')};
  const chooseAuto=[['open',clickOn(trigger)],['auto',clickOn(item('自动审查 EXP'))]];
  const seen=[];
  const result=same(await both(OriginalSelect,PermissionSelect,c.props,[
    ...chooseAuto,
    ['acknowledge',clickOn(checkbox)],
    ['withdraw',setSource(c.catalog,{value:withoutAuto})],
    ['revoked',run(()=>{seen.push(allByRole('dialog').length,trigger().disabled);})],
    ['restore',setSource(c.catalog,{value:CATALOG})],
    ['no dialog',run(()=>{seen.push(allByRole('dialog').length);})],
    ...chooseAuto.map(([label,step])=>['re'+label,step]),
    ['unchecked',run(()=>{seen.push(checkbox().checked);})],
    ['acknowledge again',clickOn(checkbox)],
    ['enable',clickOn(button('启用自动审查'))],
    ['optimistic',run(()=>{seen.push(trigger().textContent);})],
    ['both change',async({dispatch,framework})=>{dispatch(()=>{c.selection(framework).set({value:{currentValue:'danger-full-access'}});c.catalog(framework).set({value:withoutAuto});});}],
    ['fallback',run(()=>{seen.push(trigger().textContent,trigger().disabled);})],
    ['reject',async({framework})=>{pending[framework].resolve(false);}],
    ['settled',settle()],
    ['enabled',run(()=>{seen.push(trigger().disabled);})],
  ]));
  expect(seen.slice(seen.length/2)).toEqual([0,false,0,false,'自动审查','完全权限',true,false]);
  expect(lastPortRecord(result).log).toEqual([['select','auto']]);
});

it('PermissionSelect falls back to an unknown current value and clears a rejected optimistic choice',async()=>{
  // The spec's select rejects at once; the rejection settles after the click's own flush, as here.
  const pending={};
  const c=selectCase({selection:{currentValue:'custom'}},framework=>(pending[framework]=deferred()).promise);
  const seen=[];
  same(await both(OriginalSelect,PermissionSelect,c.props,[
    ['fallback',run(()=>{seen.push(trigger().textContent,trigger().querySelectorAll('svg').length);})],
    ['open',clickOn(trigger)],['choose',clickOn(item('工作区内修改'))],
    ['optimistic',run(()=>{seen.push(trigger().textContent);})],
    ['reject',async({framework})=>{pending[framework].reject(new Error('rejected'));}],
    ['settled',settle()],
    ['cleared',run(()=>{seen.push(trigger().textContent);})],
    ['projection',setSource(c.selection,{value:{currentValue:'workspace-write'}})],
    ['current',run(()=>{seen.push(trigger().textContent);})],
  ]));
  expect(seen.slice(seen.length/2)).toEqual(['Custom',1,'工作区内修改','Custom','工作区内修改']);
});

// ---- PermissionRow (permission-presets-row.client.spec.tsx) ----
const ROW_CATALOG={options:[],defaultPreset:'read-only',defaultOptions:['read-only','workspace-write','danger-full-access'].map(value=>({value,name:value}))};
const SCHEMA={uid:5,refs:{1:{type:'const',value:'read-only'},2:{type:'const',value:'workspace-write'},3:{type:'const',value:'danger-full-access'},
  4:{type:'union',list:[1,2,3]},5:{type:'object',dict:{defaultPreset:4}}}};
const view=(defaultPreset,revision=0)=>({ns:'permission',schema:SCHEMA,value:{defaultPreset},base:{defaultPreset:'read-only'},
  autoGenerate:true,applies:'live',secrets:[],revision});
const ok=value=>({ok:true,value});
const rowT=key=>zh[key] ?? key;

/**
 * One real controller per framework over a real settings mirror (the spec's derivedController): the React row drives
 * the ORIGINAL controller (settings-store.ts), the Svelte row the product port, so a controller regression shows as a
 * record difference instead of moving both sides.
 */
function rowCase(settings) {
  const props=(framework,log,React)=>{
    const ctx={remote:{settings:settings(log)}};
    const directory={store:store({value:ROW_CATALOG}),load:()=>Promise.resolve(ROW_CATALOG)};
    const Controller=framework==='react'?OriginalController:PermissionPresetSettingsController;
    const controller=new Controller(new SettingsDescribeMirror(ctx),ctx,directory);
    return {load:()=>controller.load(),select:preset=>controller.select(preset),usePermission:observe(controller.store,framework,React),t:rowT};
  };
  return props;
}
const rowButton=name=>()=>byRole('button',name);

it('PermissionRow loads the descriptor, opens the menu, and selects a new default',async()=>{
  const seen=[];
  const props=rowCase(log=>({describe:()=>Promise.resolve(ok({writable:true,hasDocument:false,namespaces:[view('read-only')]})),
    mutate:(...args)=>{log.push(['mutate',...args]);return Promise.resolve(ok(view('workspace-write',1)));}}));
  const expanded=()=>rowButton('仅可查看')().getAttribute('aria-expanded');
  const result=same(await both(OriginalRow,PermissionRow,props,[
    ['loaded',settle()],
    ['collapsed',run(()=>{seen.push(expanded());})],
    ['open',clickOn(rowButton('仅可查看'))],['expanded',run(()=>{seen.push(expanded());})],
    ['escape',keyOn('Escape')],['escaped',settle()],['closed',run(()=>{seen.push(expanded());})],
    ['open again',clickOn(rowButton('仅可查看'))],['toggle closed',clickOn(rowButton('仅可查看'))],['toggled',run(()=>{seen.push(expanded());})],
    ['open current',clickOn(rowButton('仅可查看'))],['current',clickOn(item('仅可查看'))],
    ['open other',clickOn(rowButton('仅可查看'))],['other',clickOn(item('工作区内修改'))],
    ['saved',settle()],['label',run(()=>{seen.push(rowButton('工作区内修改')().textContent);})],
  ]));
  expect(seen.slice(seen.length/2)).toEqual(['false','true','false','false','工作区内修改']);
  expect(lastPortRecord(result).log).toEqual([['mutate','permission',[{op:'set',path:['defaultPreset'],value:'workspace-write'}],0]]);
});

it('PermissionRow requires explicit acknowledgement before saving full access',async()=>{
  const seen=[];
  const props=rowCase(log=>({describe:()=>Promise.resolve(ok({writable:true,hasDocument:false,namespaces:[view('read-only')]})),
    mutate:(...args)=>{log.push(['mutate',...args]);return Promise.resolve(ok(view('danger-full-access',1)));}}));
  const result=same(await both(OriginalRow,PermissionRow,props,[
    ['loaded',settle()],
    ['open',clickOn(rowButton('仅可查看'))],['full',clickOn(item('完全权限'))],
    ['cancel',clickOn(button('取消'))],['closed',run(()=>{seen.push(allByRole('dialog','确认启用完全权限？').length);})],
    ['reopen',clickOn(rowButton('仅可查看'))],['full again',clickOn(item('完全权限'))],
    ['gate',run(()=>{seen.push(byRole('button','启用完全权限').disabled);})],
    ['acknowledge',clickOn(checkbox)],['enable',clickOn(button('启用完全权限'))],
    ['saved',settle()],['gone',run(()=>{seen.push(allByRole('dialog').length);})],
  ]));
  expect(seen.slice(seen.length/2)).toEqual([0,true,0]);
  expect(lastPortRecord(result).log).toEqual([['mutate','permission',[{op:'set',path:['defaultPreset'],value:'danger-full-access'}],0]]);
});

it('PermissionRow hides an unavailable namespace and disables a read-only provider',async()=>{
  const absent=rowCase(()=>({describe:()=>Promise.resolve(ok({writable:true,hasDocument:false,namespaces:[]})),mutate:()=>{}}));
  const [expected]=same(await both(OriginalRow,PermissionRow,absent,[['loaded',settle()]]));
  expect(expected.at(-1)).toMatchObject({root:[],portals:[]});
  const seen=[];
  const readonly=rowCase(()=>({describe:()=>Promise.resolve(ok({writable:false,hasDocument:false,namespaces:[view('read-only')]})),mutate:()=>{}}));
  same(await both(OriginalRow,PermissionRow,readonly,[['loaded',settle()],['disabled',run(()=>{seen.push(rowButton('仅可查看')().hasAttribute('disabled'));})]]));
  expect(seen).toEqual([true,true]);
});

it('PermissionRow shows loading and a contained write error',async()=>{
  const describes={};
  let current;
  const props=(framework,log,React)=>{
    current=framework;
    return rowCase(()=>({describe:()=>(describes[framework]=deferred()).promise,
      mutate:()=>Promise.resolve({ok:false,error:new RemoteError('settings/conflict','changed elsewhere',{ns:'permission',expected:1,actual:2})})}))(framework,log,React);
  };
  void current;
  const seen=[];
  same(await both(OriginalRow,PermissionRow,props,[
    ['loading',run(()=>{seen.push(rowButton('加载中')().hasAttribute('disabled'));})],
    ['answer',async({framework})=>{describes[framework].resolve(ok({writable:true,hasDocument:false,namespaces:[view('read-only')]}));}],
    ['loaded',settle()],
    ['open',clickOn(rowButton('仅可查看'))],['other',clickOn(item('工作区内修改'))],
    ['failed',settle()],['alert',run(()=>{seen.push(byRole('alert').textContent);})],
  ]));
  expect(seen.slice(seen.length/2)).toEqual([true,'changed elsewhere']);
});
