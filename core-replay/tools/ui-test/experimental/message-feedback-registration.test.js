// Registration: app/src/message-feedback/index.js on real product hosts (message-feedback/registration-bench.js), with
// app/src/input-trigger and app/src/commands (W2) for the `/feedback` decoration. (1) Chat mode: the rating buttons
// join the Turn tail's `conversation.chat.assistant-actions` list (transcript-reasoning TurnTail; id 'feedback',
// order 10, locale 'feedback') for the closing message, read the Session's feedback list on focus, and clicking the
// recorded rating retracts it for 'msg-1'. (2) Content mode: the dialog joins the composer bar's `conversation.input.overlay` list after the
// slash menu (0) and the command popup (1) as 'feedback-dialog' (order 2); `/feedback` is decorated as an action and
// opening it (feedbackUi.openSession) draws the dialog inside the composer card.
import {afterEach,beforeEach,expect,it,vi} from 'vitest';
import {stubBrowserApis} from './client-ui-voice-input-helpers.js';
import {bench,chatChildren,pluginItems,roots,TAIL,tick} from './message-feedback/registration-bench.js';
import * as inputTrigger from '../../../app/src/input-trigger/index.js';
import * as commands from '../../../app/src/commands/index.js';
import * as feedback from '../../../app/src/message-feedback/index.js';
import {en} from '../../../app/src/client-modules/packages/client/ui-message-feedback/src/client/locales.js';

const TRIGGER='@deepseek-ai/dsh-client-ui-input-trigger';
const COMMANDS='@deepseek-ai/dsh-client-ui-commands';
const NAME='@deepseek-ai/dsh-client-ui-message-feedback';
beforeEach(()=>{stubBrowserApis(vi);Element.prototype.scrollIntoView=()=>{};});
afterEach(async()=>{vi.unstubAllGlobals();document.body.replaceChildren();for(const root of roots.splice(0)) await root.fiber.dispose?.();});
const ok=value=>({ok:true,value});
function remoteOf(log,items=[]) {
  return {
    commands:{list:async()=>ok([]),execute:async()=>ok({commandId:'c',result:{kind:'success'}})},
    messageFeedback:{
      list:async request=>{log.push(['list',request]);return ok(ok({items}));},
      put:async request=>{log.push(['put',request]);return ok(ok({item:{messageId:request.messageId,rating:request.rating}}));},
      delete:async request=>{log.push(['delete',request]);return ok(ok({}));},
    },
    sessionFeedback:{record:async request=>{log.push(['record',request]);return ok(ok({}));}},
  };
}

it('adds the rating buttons to the Turn tail assistant actions for the closing message',async()=>{
  const log=[];
  // The Session already rated the closing message: clicking the recorded rating retracts it for 'msg-1'.
  const b=await bench({plugins:[[feedback,NAME]],remote:remoteOf(log,[{messageId:'msg-1',rating:'positive'}]),mode:'chat',children:chatChildren,tail:TAIL,withConversation:false});
  try {
    expect(b.host.entriesOf('conversation.chat.assistant-actions').filter(e=>e.module===NAME).map(e=>[e.options.id,e.options.order,e.locale]))
      .toEqual([['feedback',10,'feedback']]);
    const tail=document.querySelector('[data-probe-tail] [data-turn-tail="1"]');
    const [item]=pluginItems('conversation.chat.assistant-actions',NAME);
    expect(tail.contains(item)).toBe(true);
    const buttons=[...item.querySelectorAll('button')];
    buttons[0].focus();
    await tick();
    expect(log).toEqual([['list',{sessionId:'s1'}]]);
    expect(buttons.map(button=>button.getAttribute('aria-label'))).toEqual([en['action.likeActive'],en['action.dislike']]);
    buttons[0].click();
    await tick();
    expect(log.slice(1)).toMatchObject([['delete',{sessionId:'s1',messageId:'msg-1'}]]);
  } finally {await b.dispose();}
});

it('registers the dialog after the slash menu and command popup in the composer overlay; /feedback opens it in the composer card',async()=>{
  const log=[];
  const b=await bench({plugins:[[inputTrigger,TRIGGER],[commands,COMMANDS],[feedback,NAME]],remote:remoteOf(log)});
  try {
    expect(b.host.entriesOf('conversation.input.overlay').map(e=>[e.module,e.options.id,e.options.order,e.locale]))
      .toEqual([[TRIGGER,'slash-menu',0,'slash.menu'],[COMMANDS,'command-popup',1,'command'],[NAME,'feedback-dialog',2,'feedback']]);
    const [item]=pluginItems('conversation.input.overlay',NAME);
    expect(item.closest('[data-composer-card]')).toBeTruthy();
    expect(document.querySelector('[role="dialog"]')).toBeNull();
    const decorated=b.ctx.commandUi.live.decorations.get('feedback');
    expect(decorated.ui.kind).toBe('action');
    expect(b.ctx.get('feedbackUi')).toBeTruthy();
    decorated.ui.run({sessionId:'s1'});
    await tick();
    const dialog=document.querySelector('[role="dialog"]');
    expect(dialog).toBeTruthy();
    expect(dialog.textContent).toContain(en['dialog.title']);
  } finally {await b.dispose();}
});
