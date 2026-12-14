// Registration parity of register.js for client-ui-voice-input, client-ui-read-aloud, client-ui-cot-translation and
// client-ui-claude-code-mods: the original mount.ts and the port record the same services, effects, dictionaries,
// slot injections and registrations (names, ids, keys, orders, locale, inject faces, component names) and Remote use.
import {expect,it} from 'vitest';
import {recordRegistration} from './client-ui-voice-input-helpers.js';
import {stubConfigForm} from '../../../../dsh-rust-port-checks/original-841f76d/packages/test-support/client-runtime/src/config-form.ts';
import * as voiceOriginal from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-voice-input/src/client/mount.ts';
import * as readOriginal from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-read-aloud/src/client/mount.ts';
import * as cotOriginal from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-cot-translation/src/client/mount.ts';
import * as modsOriginal from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-claude-code-mods/src/client/mount.ts';
import * as voice from '../../../app/src/experimental/client-ui-voice-input/register.js';
import * as read from '../../../app/src/experimental/client-ui-read-aloud/register.js';
import * as cot from '../../../app/src/experimental/client-ui-cot-translation/register.js';
import * as mods from '../../../app/src/experimental/client-ui-claude-code-mods/register.js';

const cases=[
  ['client-ui-voice-input',voiceOriginal,'mountVoiceInput',voice,'mountVoiceInput',{}],
  ['client-ui-read-aloud',readOriginal,'mountReadAloud',read,'mountReadAloud',{}],
  ['client-ui-cot-translation',cotOriginal,'mountTranslation',cot,'mountTranslation',{remote:{cotTranslation:{
    limits:async()=>({ok:true,value:{preferences:{provider:'bing',targetLanguage:'auto'},maxTextChars:4000,availableProviders:['bing']}}),
    translate:async()=>({ok:true,value:''})}}}],
  ['client-ui-claude-code-mods',modsOriginal,'mountModsBand',mods,'mountModsBand',{remote:{claudeCodeMods:{
    watchBand:()=>({async *[Symbol.asyncIterator](){},dispose(){}}),pressBand:async()=>({ok:true,value:undefined})}}}],
];

for(const [name,original,originalMount,port,portMount,options] of cases) it(`${name} register.js matches the original mount`,async()=>{
  expect(port.inject).toEqual(original.inject);
  expect(typeof port.apply).toBe('function');
  expect(port.name).toMatch(/^@deepseek-ai\//);
  const record=async(module,fn)=>recordRegistration(ctx=>module[fn](ctx,{}),
    {...options,configForm:name==='client-ui-cot-translation'?stubConfigForm().scope:undefined});
  const expected=await record(original,originalMount);
  const actual=await record(port,portMount);
  expect(actual).toEqual(expected);
  expect(expected.some(event=>event[0]==='slots.register')).toBe(true);
});
