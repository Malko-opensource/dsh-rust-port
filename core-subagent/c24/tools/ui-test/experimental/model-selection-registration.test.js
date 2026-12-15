// Registration: app/src/model-selection/index.js on the real product hosts (input-trigger/registration-bench.js), after
// app/src/input-trigger/index.js and app/src/commands/index.js (its `commandUi` dependency) and the product's
// uiResponsive service (app/src/responsive-service.js, owner of the seat's useMobile prop). The plugin provides
// ctx.modelDirectories, registers the `model` dictionaries, the /model popupSelect contribution and its seat
// `conversation.input.model` (locale 'model', three session child slots). The composer bar (app/src/composer/
// ComposerBar.svelte) renders that seat with the product ModelPicker as its fallback: without the plugin the fallback
// fills the seat; with it the ported ModelSelect does and the fallback is gone.
import {afterEach,beforeEach,expect,it} from 'vitest';
import {bench,pluginItems,roots,slot,tick} from './input-trigger/registration-bench.js';
import * as inputTrigger from '../../../app/src/input-trigger/index.js';
import * as commands from '../../../app/src/commands/index.js';
import * as modelSelection from '../../../app/src/model-selection/index.js';
import {ModelDirectoryResolver} from '../../../app/src/model-selection/service.js';
import ModelSelect from '../../../app/src/model-selection/ModelSelect.svelte';
import UiResponsiveService from '../../../app/src/responsive-service.js';
import {en} from '../../../app/src/model-selection/locales.js';

const TRIGGER='@deepseek-ai/dsh-client-ui-input-trigger';
const COMMANDS='@deepseek-ai/dsh-client-ui-commands';
const NAME='@deepseek-ai/dsh-client-ui-model-selection';
const CATALOG={groups:[{id:'deepseek-official',name:'DeepSeek',models:[
  {id:'deepseek-v4-flash',name:'DeepSeek-V4-Flash',reasoning:{efforts:[{id:'high',name:'High'}],defaultEffort:'high'}},
  {id:'deepseek-v4-pro',name:'DeepSeek-V4-Pro'}]}]};
beforeEach(()=>{Element.prototype.scrollIntoView=()=>{};});
afterEach(async()=>{document.body.replaceChildren();for(const root of roots.splice(0)) await root.fiber.dispose?.();});

async function seat(plugins) {
  const selected=[];
  const session={modelCatalog:async()=>({ok:true,value:CATALOG}),
    selectModel:async request=>{selected.push(request);return {ok:true,value:undefined};}};
  const b=await bench({plugins,remote:{session,subagents:{selectModelByUser:async()=>({ok:true,value:undefined})},
    commands:{list:async()=>({ok:true,value:[]}),execute:async()=>({ok:true,value:{commandId:'c',result:{kind:'success'}}})}},
    extra:ctx=>{ctx.provide('remote.session',ctx.get('remote').session);ctx.plugin(UiResponsiveService);},
    // The shared conversation object's composer inputs (createConversationSession options.composer): the ModelPicker
    // fallback reads its catalog through them.
    composer:{composer:{language:'en',readCatalog:async()=>({ok:true,value:CATALOG}),selectModel:async()=>({ok:true,value:{selected:null}})}}});
  // The Session's durable model-selection projection: nothing chosen yet.
  b.binding.session.projections.faceOf('modelSelection').set({lastUsed:null,next:null});
  await tick();
  return {b,selected};
}

it('without the plugin the composer model seat shows the ModelPicker fallback',async()=>{
  const {b}=await seat([[inputTrigger,TRIGGER],[commands,COMMANDS]]);
  try {
    const outlet=slot('conversation.input.model');
    expect(outlet).toBeTruthy();
    expect(outlet.closest('[data-composer-card]')).toBeTruthy();
    await tick();
    expect(outlet.innerHTML).toContain('<select aria-label="'+en['trigger.selectAria']+'"');
    expect(outlet.querySelector('[aria-haspopup="menu"]')).toBeNull();
  } finally {await b.dispose();}
});

it('registers the /model contribution and fills the composer model seat with ModelSelect; the fallback disappears',async()=>{
  const {b,selected}=await seat([[inputTrigger,TRIGGER],[commands,COMMANDS],[modelSelection,NAME]]);
  try {
    expect(b.ctx.get('modelDirectories')).toBeInstanceOf(ModelDirectoryResolver);
    // The seat registration: its locale namespace, three session child slots, the Svelte seat component.
    expect(b.host.entriesOf('conversation.input.model').map(e=>[e.module,e.locale,e.component])).toEqual([[NAME,'model',ModelSelect]]);
    expect(b.host.specOf('conversation.input.model.label')).toMatchObject({kind:'single',scope:'session',inline:true});
    expect(b.host.specOf('conversation.input.model.options')).toMatchObject({kind:'list',scope:'session'});
    expect(b.host.specOf('conversation.input.model.pane')).toMatchObject({kind:'keyed',scope:'session'});
    // The /model popupSelect contribution sits in the '/' catalog of the commands plugin.
    const controller=b.ctx.inputTriggers.sessionOf(b.binding.ctx);
    controller.track('/',1,{tier:'plain'},1);
    await tick();
    expect([...document.querySelectorAll('[data-trigger-menu] [role="option"]')].map(o=>o.textContent)).toContain(en['command.label']+en['command.description']);
    controller.track('',0,{tier:'plain'},2);
    await tick();
    // The seat: ModelSelect fills it, the ModelPicker fallback is gone.
    const [item]=pluginItems('conversation.input.model',NAME);
    expect(item).toBeTruthy();
    expect(item.closest('[data-composer-card]')).toBeTruthy();
    expect(slot('conversation.input.model').querySelector('select')).toBeNull();
    const trigger=item.querySelector('button[aria-haspopup="menu"]');
    expect(trigger.getAttribute('aria-label')).toBe(en['trigger.selectAria']);
    // Opening loads the shared catalog and lists it in the document portal; picking submits through remote.session.
    trigger.click();
    await tick();
    const rows=[...document.querySelectorAll('[data-document-portal] [role="menuitemradio"]')];
    expect(rows.map(row=>row.textContent)).toEqual(['DeepSeek-V4-Flash','DeepSeek-V4-Pro']);
    rows[1].click();
    await tick();
    expect(selected).toEqual([{sessionId:b.binding.sessionId,provider:'deepseek-official',model:'deepseek-v4-pro'}]);
  } finally {await b.dispose();}
});
