// Registration: app/src/input-trigger/index.js on the real product hosts (input-trigger/registration-bench.js). The
// plugin provides ctx.inputTriggers, registers the `slash.menu` dictionaries and its MenuView entry into the composer
// bar's `conversation.input.overlay` list slot (id 'slash-menu', order 0, locale 'slash.menu'); a menu opened on the
// main Session's controller renders inside the composer card.
import {afterEach,beforeEach,expect,it} from 'vitest';
import {bench,pluginItems,roots,slot,tick} from './input-trigger/registration-bench.js';
import * as inputTrigger from '../../../app/src/input-trigger/index.js';
import {InputTriggerService} from '../../../app/src/input-trigger/service.js';

const NAME='@deepseek-ai/dsh-client-ui-input-trigger';
// jsdom has no scrollIntoView; MenuView calls it on the highlighted option (as menu-view.client.spec.tsx stubs it).
beforeEach(()=>{Element.prototype.scrollIntoView=()=>{};});
afterEach(async()=>{document.body.replaceChildren();for(const root of roots.splice(0)) await root.fiber.dispose?.();});

it('registers MenuView into the composer overlay and renders the main Session menu inside the composer card',async()=>{
  const b=await bench({plugins:[[inputTrigger,NAME]]});
  try {
    expect(b.ctx.get('inputTriggers')).toBeInstanceOf(InputTriggerService);
    expect(b.host.entriesOf('conversation.input.overlay').map(e=>[e.module,e.options.id,e.options.order,e.locale]))
      .toEqual([[NAME,'slash-menu',0,'slash.menu']]);
    // Closed menu: the overlay item is mounted and renders nothing.
    const [item]=pluginItems('conversation.input.overlay',NAME);
    expect(item.closest('[data-composer-card]')).toBeTruthy();
    expect(item.querySelector('[data-trigger-menu]')).toBeNull();
    // The overlay inject resolves the slot Session's controller; tracking a '/' opens its menu.
    const controller=b.ctx.inputTriggers.sessionOf(b.binding.ctx);
    b.ctx.effect(()=>b.ctx.inputTriggers.registerSource({trigger:'/',name:'command',
      candidates:async()=>[{name:'goal',description:'Set up a goal'},{name:'plan'}],onPick:()=>undefined}));
    controller.track('/',1,{tier:'plain'},1);
    await tick();
    const menu=item.querySelector('[data-trigger-menu]');
    expect(menu).toBeTruthy();
    expect([...menu.querySelectorAll('[role="option"]')].map(o=>o.textContent)).toEqual(['goalSet up a goal','plan']);
    // The group title reads the registered dictionary through the product locale (en).
    expect(menu.querySelector('[data-source="command"]').textContent).toBe('Commands');
    expect(menu.querySelector('[role="listbox"]').getAttribute('aria-label')).toBe('Trigger suggestions');
    // A pointer pick routes back through the controller and closes the menu.
    menu.querySelectorAll('[role="option"]')[1].dispatchEvent(new MouseEvent('mousedown',{bubbles:true,cancelable:true}));
    await tick();
    expect(item.querySelector('[data-trigger-menu]')).toBeNull();
    expect(slot('conversation.input.overlay').closest('[data-slot="conversation.composer.bar"]')).toBeTruthy();
  } finally {await b.dispose();}
});
