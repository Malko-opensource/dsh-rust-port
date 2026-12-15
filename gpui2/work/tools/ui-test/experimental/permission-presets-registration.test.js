// Registration: app/src/permission-presets/index.js on real product hosts, after app/src/input-trigger and
// app/src/commands (W2; `commandUi`). (1) The composer bench (input-trigger/registration-bench.js: real SlotRegistry,
// product locale, real UiSession over session-bench.js, the composer and chat halves): the chip registers into the
// composer bar's `conversation.input.permission` outlet (ComposerBar.svelte), reads the Session's `permissions`
// projection and the process catalog, a pick writes `/permission <preset>` through the live Session, and the
// `permission` command is decorated as a popupSelect. (2) A settings bench: the product Display group host
// (settings-views/GeneralGroup/DisplayGroup.svelte, declared as settings-views/plugin.js declares it) lists the row
// (id 'permission', order 0, locale 'settings.permission') before a sibling of order 15.
import {afterEach,beforeEach,expect,it,vi} from 'vitest';
import {stubBrowserApis} from './client-ui-voice-input-helpers.js';
import {bench,install,pluginItems,roots,tick} from './input-trigger/registration-bench.js';
import * as inputTrigger from '../../../app/src/input-trigger/index.js';
import * as commands from '../../../app/src/commands/index.js';
import * as presets from '../../../app/src/permission-presets/index.js';
import RootOutlet from '../../../app/src/RootOutlet.svelte';
import {mountComponent} from '../mount.svelte.js';
import {Context} from '../../../app/src/ported/vendor/cordis/src/index.js';
import {SlotRegistry} from '../../../app/src/client-modules/packages/client/ui-renderer/src/client/registry.js';
import {installProductLocale} from '../../../app/src/product-locale.js';
import {createSnapshotStore} from '../../../app/src/ported/packages/client/store/src/client/index.ts';
import {SettingsDescribeMirror} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-settings/src/client/settings-mirror.ts';
import {accessEn,en} from '../../../app/src/ported/packages/client/ui-permission-presets/src/client/locales.ts';
import DisplayGroupRoot from './permission-presets/DisplayGroupRoot.svelte';
import Sibling from './permission-presets/Sibling.svelte';

const TRIGGER='@deepseek-ai/dsh-client-ui-input-trigger';
const COMMANDS='@deepseek-ai/dsh-client-ui-commands';
const NAME='@deepseek-ai/dsh-client-ui-permission-presets';
beforeEach(()=>{stubBrowserApis(vi);Element.prototype.scrollIntoView=()=>{};});
afterEach(async()=>{vi.unstubAllGlobals();document.body.replaceChildren();for(const root of roots.splice(0)) await root.fiber.dispose?.();});

const ok=value=>({ok:true,value});
const CATALOG={options:['read-only','workspace-write'].map(value=>({value,name:value})),defaultPreset:'read-only',
  defaultOptions:['read-only','workspace-write','danger-full-access'].map(value=>({value,name:value}))};
const SCHEMA={uid:5,refs:{1:{type:'const',value:'read-only'},2:{type:'const',value:'workspace-write'},3:{type:'const',value:'danger-full-access'},
  4:{type:'union',list:[1,2,3]},5:{type:'object',dict:{defaultPreset:4}}}};
const view=(defaultPreset,revision=0)=>({ns:'permission',schema:SCHEMA,value:{defaultPreset},base:{defaultPreset:'read-only'},
  autoGenerate:true,applies:'live',secrets:[],revision});
/** Remote namespaces the plugin reads: the process catalog and the settings document. */
function remoteOf(log) {
  return {commands:{list:async()=>ok([]),execute:async()=>ok({commandId:'c',result:{kind:'success'}})},
    permissionPresets:{catalog:async()=>{log.push('catalog');return ok(CATALOG);}},
    settings:{describe:async()=>ok({writable:true,hasDocument:false,namespaces:[view('read-only')]}),
      mutate:async(...args)=>{log.push(['mutate',...args]);return ok(view(args[1][0].value,1));}}};
}
/** Services the plugin injects beyond the composer bench: connection generation, settingsSchema, configForms.describe. */
function services(ctx) {
  ctx.provide('connection',{generation:createSnapshotStore({id:'g1'})});
  ctx.provide('settingsSchema',{});
  const forms=ctx.get('configForms');
  if(forms===undefined) ctx.provide('configForms',{describe:()=>new SettingsDescribeMirror(ctx)});
  else forms.describe=()=>new SettingsDescribeMirror(ctx);
}

it('registers the chip into the composer permission outlet and decorates /permission; a pick writes through the Session',async()=>{
  const log=[];
  const b=await bench({plugins:[[inputTrigger,TRIGGER],[commands,COMMANDS],[presets,NAME]],remote:remoteOf(log),extra:services});
  try {
    expect(b.host.entriesOf('conversation.input.permission').map(e=>[e.module,e.options.id,e.options.order,e.locale]))
      .toEqual([[NAME,undefined,undefined,'permission.access']]);
    const [outlet]=pluginItems('conversation.input.permission',NAME);
    expect(outlet).toBeTruthy();
    expect(outlet.closest('[data-composer-card]')).toBeTruthy();
    // Renders nothing until the Session's projection is present.
    expect(outlet.querySelector('button')).toBeNull();
    b.binding.session.command=async line=>{log.push(['command',line]);return ok({matched:true});};
    b.binding.session.projections.faceOf('permissions').set({currentValue:'read-only'});
    await tick();
    const trigger=outlet.querySelector('button');
    expect(trigger.textContent).toBe(accessEn['preset.readOnly']);
    trigger.click();
    await tick();
    const rows=[...document.querySelectorAll('[role="menuitem"], [role="menuitemradio"]')];
    expect(rows.map(row=>row.textContent)).toHaveLength(2);
    rows[1].click();
    await tick();
    expect(log.filter(entry=>entry[0]==='command')).toEqual([['command','/permission workspace-write']]);
    // The `permission` command is decorated (popupSelect) on the real CommandUiRuntime.
    const decorated=b.ctx.commandUi.live.decorations.get('permission');
    expect(decorated.ui.kind).toBe('popupSelect');
    expect(decorated.available({sessionId:b.binding.sessionId})).toBe(true);
    expect((await decorated.ui.options({sessionId:b.binding.sessionId})).map(o=>o.id)).toEqual(['read-only','workspace-write']);
  } finally {await b.dispose();}
});

it('lists the settings row in the product Display group host before an order-15 sibling and saves a new default',async()=>{
  const log=[];
  const ctx=new Context();
  roots.push(ctx);
  const remote=remoteOf(log);
  ctx.provide('remote',{$on:()=>()=>{},...remote});
  for(const [key,value] of Object.entries(remote)) ctx.provide('remote.'+key,value);
  services(ctx);
  ctx.provide('commandUi',{decorate:()=>()=>{},dismiss:()=>{}});
  ctx.provide('sessions',{binding:()=>undefined});
  const slots=new SlotRegistry(ctx);
  const locale=installProductLocale(ctx,{languages:['en']});
  slots.installLocale(locale);
  slots.provideRoot({hooks:{},keyedHooks:{},props:{}});
  await install(ctx,presets).await?.();
  await install(ctx,{name:'sibling',inject:['slots'],apply:plugin=>{plugin.slots.inject('settings.general.group.display.item',
    ()=>plugin.slots.register({name:'settings.general.group.display.item',id:'developer-tools',order:15},Sibling));}}).await?.();
  slots.register({name:'root',children:{'settings.general.group.display.item':{kind:'list',scope:'root'}}},DisplayGroupRoot);
  const host=slots.hostFace();
  await tick();
  expect(host.entriesOf('settings.general.group.display.item').map(e=>[e.module,e.options.id,e.options.order,e.locale]))
    .toEqual([[NAME,'permission',0,'settings.permission'],['sibling','developer-tools',15,undefined]]);
  const target=document.body.appendChild(document.createElement('div'));
  const viewer=mountComponent(RootOutlet,target,{registry:host,owner:{}});
  try {
    await tick(20);
    const items=[...target.querySelectorAll('[data-slot="settings.general.group.display.item"] > [data-plugin]')];
    expect(items.map(item=>item.getAttribute('data-plugin'))).toEqual([NAME,'sibling']);
    const row=items[0];
    expect(row.textContent).toContain(en.title);
    expect(row.querySelector('button').textContent).toBe(en['preset.readOnly']);
    const button=row.querySelector('button');
    button.click();
    await tick();
    const option=[...document.querySelectorAll('[role="menuitem"], [role="menuitemradio"]')].find(o=>/workspace/i.test(o.textContent));
    if(option!==undefined) {
      option.click();
      await tick();
      expect(log.filter(entry=>entry[0]==='mutate')).toEqual([['mutate','permission',[{op:'set',path:['defaultPreset'],value:'workspace-write'}],0]]);
    } else throw new Error('settings menu did not open');
  } finally {await viewer.destroy();}
});
