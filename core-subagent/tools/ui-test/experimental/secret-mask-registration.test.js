// ui-secret-mask registration: the port (app/src/secret-mask/plugin.js) loads as the Loader loads it on a real
// SlotRegistry with the product locale and a real UiSession over session-bench.js, after the product ui-conversation
// half (the uiConversation service and its UserText registry) and the ui-chat half. The product has no
// `conversation.user.text` Factory (original ui-conversation apply.ts:166-187); a test stand-in registers it with the
// original options (secret-mask/user-text-factory.js), and the root probe renders it as the user message row does.
import {afterEach,expect,it} from 'vitest';
import {flushSync} from 'svelte';
import {bench,slot,tick} from './plan/registration-bench.js';
import * as secretMask from '../../../app/src/secret-mask/plugin.js';
import * as userTextFactory from './secret-mask/user-text-factory.js';
import SecretText from '../../../app/src/secret-mask/SecretText.svelte';

const cleanups=[];
afterEach(async()=>{for(const cleanup of cleanups.splice(0).reverse()) await cleanup();document.body.replaceChildren();});
const KEY='sk-proj-AbCdEfGhIjKlMnOpQrStUvWxYz0123456789abcd';

it('loads on the real registry: inject list, UserText rule, keyed secret node with its dictionaries; teardown empties it',async()=>{
  expect(secretMask.inject).toEqual(['locale','slots','uiConversation']);
  const b=await bench({plugins:[userTextFactory,secretMask],mode:'userText',owner:{text:'key '+KEY+' end'}});
  cleanups.push(b.dispose);
  const entries=b.host.entriesOf('conversation.user.text.node').filter(entry=>entry.options.key==='secret');
  expect(entries).toHaveLength(1);
  expect(entries[0]).toMatchObject({component:SecretText,module:secretMask.name,options:{key:'secret',priority:100},locale:'secretMask'});
  expect(b.ctx.get('locale').bind('secretMask')('secret.reveal')).toBeTruthy();
  const evaluate=b.ctx.get('uiConversation').userText.createEvaluator();
  expect(evaluate({text:'key '+KEY,facts:{}}).map(node=>node.id)).toContain('secret');
  await b.fibers.at(-1).dispose();
  expect(b.host.entriesOf('conversation.user.text.node').filter(entry=>entry.options.key==='secret')).toEqual([]);
  expect(b.ctx.get('uiConversation').userText.createEvaluator()({text:'key '+KEY,facts:{}}).map(node=>node.id)).not.toContain('secret');
});

it('masks a sent credential inside the user text Factory and reveals it in place',async()=>{
  const b=await bench({plugins:[userTextFactory,secretMask],mode:'userText',owner:{text:'key '+KEY+' end'}});
  cleanups.push(b.dispose);
  const root=document.querySelector('[data-probe-user-text]');
  const node=[...root.querySelectorAll('[data-slot="conversation.user.text.node"]')].find(item=>item.getAttribute('data-plugin')===secretMask.name);
  expect(node).toBeTruthy();
  expect(root.textContent).not.toContain(KEY);
  expect(root.textContent).toContain('key ');
  const toggle=node.querySelector('button[aria-pressed]');
  expect(toggle.getAttribute('aria-pressed')).toBe('false');
  flushSync(()=>toggle.click());
  await tick(2);
  expect(root.textContent).toContain(KEY);
  expect(toggle.getAttribute('aria-pressed')).toBe('true');
});
