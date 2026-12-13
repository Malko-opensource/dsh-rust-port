// Registration: app/src/commands/index.js on the real product hosts (input-trigger/registration-bench.js), after
// app/src/input-trigger/index.js (its `inputTriggers` dependency). The plugin provides ctx.commandUi, registers the '/'
// `command` source on ctx.inputTriggers, the `command` dictionaries, and its PopupSelectView entry into the composer
// bar's `conversation.input.overlay` list slot (id 'command-popup', order 1, locale 'command'), after the slash menu
// (order 0). The '/' menu lists the Session's Host catalog with the built-in faces, and a contribution's popup opens
// in the composer card.
import {afterEach,beforeEach,expect,it} from 'vitest';
import {bench,pluginItems,roots,tick} from './input-trigger/registration-bench.js';
import * as inputTrigger from '../../../app/src/input-trigger/index.js';
import * as commands from '../../../app/src/commands/index.js';
import {CommandUiRuntime} from '../../../app/src/commands/service.js';
import {en} from '../../../app/src/commands/locales.js';

const TRIGGER='@deepseek-ai/dsh-client-ui-input-trigger';
const NAME='@deepseek-ai/dsh-client-ui-commands';
beforeEach(()=>{Element.prototype.scrollIntoView=()=>{};});
afterEach(async()=>{document.body.replaceChildren();for(const root of roots.splice(0)) await root.fiber.dispose?.();});

it('registers the command popup after the slash menu in the composer overlay; the / menu lists the Host catalog and a contribution popup opens in the composer card',async()=>{
  const executed=[];
  const commandsRemote={list:async()=>({ok:true,value:[{name:'goal',definitionId:'@deepseek-ai/dsh-command-goal',description:'Set a goal',input:{hint:'<objective>'}},
    {name:'deploy',description:'third-party command'}]}),
    execute:async(sessionId,line)=>{executed.push([sessionId,line]);return {ok:true,value:{commandId:'c1',result:{kind:'success'}}};}};
  const b=await bench({plugins:[[inputTrigger,TRIGGER],[commands,NAME]],remote:{commands:commandsRemote}});
  try {
    expect(b.ctx.get('commandUi')).toBeInstanceOf(CommandUiRuntime);
    expect(b.host.entriesOf('conversation.input.overlay').map(e=>[e.module,e.options.id,e.options.order,e.locale]))
      .toEqual([[TRIGGER,'slash-menu',0,'slash.menu'],[NAME,'command-popup',1,'command']]);
    const [menuItem]=pluginItems('conversation.input.overlay',TRIGGER);
    const [popupItem]=pluginItems('conversation.input.overlay',NAME);
    expect(popupItem.closest('[data-composer-card]')).toBeTruthy();
    // DOM order follows the slot order: the slash menu item, then the command popup item.
    expect(menuItem.compareDocumentPosition(popupItem)&Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    // The '/' source is the commands plugin's: the menu lists the Session's catalog under the localized sections.
    b.ctx.commandUi.register({name:'theme',label:()=>'Theme',description:()=>'Pick a theme',available:()=>true,
      ui:{kind:'popupSelect',options:async()=>[{id:'dark',label:'Dark'},{id:'light',label:'Light',active:true}],onSelect:()=>{}}});
    const controller=b.ctx.inputTriggers.sessionOf(b.binding.ctx);
    controller.track('/',1,{tier:'plain'},1);
    await tick();
    const menu=menuItem.querySelector('[data-trigger-menu]');
    expect([...menu.querySelectorAll('[role="option"]')].map(o=>o.textContent))
      .toEqual([en['label.goal']+en['description.goal'],'deploythird-party command','ThemePick a theme']);
    // Rows carry the localized section headings (the Add and Commands sections, empty query).
    expect([...menu.querySelectorAll('[role="presentation"]')].map(o=>o.textContent)).toEqual([en['section.add'],en['section.commands']]);
    // Picking the contribution opens its popupSelect card in the command-popup item.
    menu.querySelectorAll('[role="option"]')[2].dispatchEvent(new MouseEvent('mousedown',{bubbles:true,cancelable:true}));
    await tick();
    expect(menuItem.querySelector('[data-trigger-menu]')).toBeNull();
    const card=popupItem.querySelector('[aria-label="/theme options"]');
    expect(card).toBeTruthy();
    expect([...card.querySelectorAll('[role="option"]')].map(o=>[o.textContent,o.getAttribute('aria-selected')]))
      .toEqual([['Dark','false'],['Light','true']]);
    expect(executed).toEqual([]);
  } finally {await b.dispose();}
});
