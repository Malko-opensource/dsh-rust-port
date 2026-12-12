// Parity of the ui-secret-mask port: the ORIGINAL React SecretText (packages/client/ui-secret-mask/src/client/
// SecretText.tsx @ 841f76d) and app/src/secret-mask/SecretText.svelte get the same props and clicks; normalized DOM is
// compared after every step. The cases replay the 3 cases of tests/secret-text.client.spec.tsx (same data, clicks and
// rerender), plus the spec's own expectations checked on the port's DOM, and masked forms with kept text between runs.
import {ORIGINAL_ROOT} from '../../sibling-repos.mjs';
import {afterEach,describe,expect,it} from 'vitest';
import {both,run,translator,click} from './experimental-ui-kit.js';
import {SecretText as Original} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-secret-mask/src/client/SecretText.tsx';
import * as originalLocales from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-secret-mask/src/client/locales.ts';
import SecretText from '../../../app/src/secret-mask/SecretText.svelte';
import * as locales from '../../../app/src/client-modules/packages/client/ui-secret-mask/src/client/locales.js';
import {readFileSync} from 'node:fs';

afterEach(()=>{document.body.replaceChildren();});
// Assembled at run time so the repository holds no literal in a credential format (as the spec does).
const KEY=['sk','-','0123456789abcdef0123456789abcdef'].join('');
const OTHER=['sk','-','fedcba9876543210fedcba9876543210'].join('');
const masked=value=>value.slice(0,8)+'*'.repeat(value.length-8);
const owner=(raw,interactive,maskedForm=masked(raw))=>({node:{id:'secret',start:0,end:raw.length,data:{masked:maskedForm}},raw,interactive});
const props=(raw,interactive,dictionary=locales.zh,maskedForm)=>()=>({...owner(raw,interactive,maskedForm),t:translator(dictionary)});
const same=([expected,actual])=>expect(actual).toEqual(expected);

describe('SecretText parity (secret-text.client.spec.tsx)',()=>{
  it('carries the original dictionaries and CSS module',()=>{
    const {NS,...dictionaries}=locales;
    const {NS:originalNS,...originalDictionaries}=originalLocales;
    expect(NS).toBe(originalNS);
    expect(dictionaries).toEqual(originalDictionaries);
    expect(readFileSync('app/src/ported/packages/client/ui-secret-mask/src/client/SecretText.module.css','utf8'))
      .toBe(readFileSync(ORIGINAL_ROOT+'/packages/client/ui-secret-mask/src/client/SecretText.module.css','utf8'));
  });

  it('draws only the masked form without a control in non-interactive text',async()=>{
    const result=await both(Original,SecretText,props(KEY,false),[]);
    same(result);
    const [, actual]=result;
    expect(JSON.stringify(actual[0].root)).not.toContain('"button"');
    const target=document.body.appendChild(document.createElement('div'));
    const records=await run('svelte',SecretText,props(KEY,false),[['check',({query})=>{
      expect(query('[data-secret]').textContent).toBe(masked(KEY));
      expect(query('button')).toBeNull();
    }]]);
    target.remove();
    expect(records).toHaveLength(2);
  });

  it('reveals and hides the value from its own control',async()=>{
    const steps=[
      ['before',({query})=>{
        expect(query('[data-secret]').textContent).toBe(masked(KEY));
        const reveal=query('button[aria-label="显示密钥"]');
        expect(reveal.getAttribute('aria-pressed')).toBe('false');
        expect(reveal.querySelector('svg')).not.toBeNull();
      }],
      ['reveal',click('button[aria-label="显示密钥"]')],
      ['revealed',({query})=>{
        expect(query('[data-secret]').textContent).toBe(KEY);
        expect(query('button[aria-label="隐藏密钥"]').getAttribute('aria-pressed')).toBe('true');
      }],
      ['hide',click('button[aria-label="隐藏密钥"]')],
      ['hidden',({query})=>{expect(query('[data-secret]').textContent).toBe(masked(KEY));}],
    ];
    same(await both(Original,SecretText,props(KEY,true),steps));
  });

  it('starts masked again when a different credential reuses the same element',async()=>{
    const steps=[
      ['reveal',click('button[aria-label="Show secret"]')],
      ['rerender other',({update})=>update(owner(OTHER,true))],
      ['check',({query})=>{
        expect(query('[data-secret]').textContent).toBe(masked(OTHER));
        expect(query('button[aria-label="Show secret"]').getAttribute('aria-pressed')).toBe('false');
      }],
      // The first value again: the held revealed value matches it, so it shows revealed (SecretText.tsx:52-54).
      ['rerender key',({update})=>update(owner(KEY,true))],
      ['hide again',click('button[aria-label="Hide secret"]')],
      ['reveal again',click('button[aria-label="Show secret"]')],
      ['non-interactive',({update})=>update({interactive:false})],
      ['interactive again',({update})=>update({interactive:true})],
    ];
    same(await both(Original,SecretText,props(KEY,true,locales.en),steps));
  });

  it('splits masks and kept text into separate runs, line breaks in place',async()=>{
    const form='ab**cd\n***e';
    same(await both(Original,SecretText,props('abXYcd\nXYZe',true,locales.en,form),[
      ['reveal',click('button[aria-label="Show secret"]')],
    ]));
    same(await both(Original,SecretText,props('XYZ',false,locales.en,'***'),[]));
  });
});
