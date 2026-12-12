// Parity: original client-ui-cot-translation components (React) vs the Svelte port in
// app/src/experimental/client-ui-cot-translation. Replays the original translation-body and preferences-form client specs:
// the reasoning content goes through the product's factory dispatcher (FactoryOutlet over a probe definition); the
// preference form is the original TranslationPreferencesForm on the React side and the JS port on the Svelte side, both
// over the original test runtime's stub config form scope.
import {afterEach,expect,it} from 'vitest';
import {both,click,observe,store,translator} from './experimental-ui-kit.js';
import {childSlots} from './parity.js';
import {choose,settle,withValues} from './client-ui-voice-input-helpers.js';
import {typeInto} from './experimental-ui-kit.js';
import {TranslationBody as OriginalBody} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-cot-translation/src/client/TranslationBody.tsx';
import {TranslationSettings as OriginalSettings} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-cot-translation/src/client/TranslationSettings.tsx';
import {TranslationPreferencesForm as OriginalForm} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-cot-translation/src/client/preferences-form.ts';
import {stubConfigForm} from '../../../../dsh-rust-port-checks/original-841f76d/packages/test-support/client-runtime/src/config-form.ts';
import {en} from '../../../app/src/client-modules/packages/experimental/client-ui-cot-translation/src/client/locales.js';
import TranslationBody from '../../../app/src/experimental/client-ui-cot-translation/TranslationBody.svelte';
import TranslationSettings from '../../../app/src/experimental/client-ui-cot-translation/TranslationSettings.svelte';
import {TranslationPreferencesForm} from '../../../app/src/experimental/client-ui-cot-translation/preferences-form.js';

const t=translator(en);
afterEach(()=>{document.body.replaceChildren();});
// Exact comparison: no whitespace, id or value normalization beyond the kit's own snapshot rules.
const same=([expected,actual])=>expect(actual).toEqual(expected);
// A snapshot taken mid-way through the fragment request loop (React's act drains more microtasks than Svelte's flush)
// is transient: compare every record except the named ones, each followed by a settle step.
const settled=(transient,[expected,actual])=>same([expected,actual].map(records=>records.filter(r=>!transient.includes(r.step))));
const kit=childSlots('cotTranslation',{},['conversation.chat.reasoning.content']);
const clickText=text=>async api=>{api.dispatch(()=>[...api.queryAll('button')].find(b=>b.textContent===text).click());};

function bodyProps(options={}) {
  const stores={};
  return [stores,(framework,log,React)=>{
    stores.preferences=store({provider:'google',targetLanguage:'auto'});
    stores.locale=store({active:'zh',locales:[],revision:0});
    stores.limit=store(4000);
    const pending=[...(options.results??[])];
    return {rawText:'Raw model reasoning',text:options.text??'Original paragraph',running:false,t,
      renderFactorySlot:kit.renderFactorySlot(framework,React),
      translate:async(request,signal)=>{log.push(['translate',request]);const next=pending.shift();
        if(next instanceof Error) throw next;if(next) return await next(signal);
        return `${request.provider}:${request.targetLanguage}:${request.text}`;},
      usePreferences:observe(stores.preferences,framework,React),useTranslationLocale:observe(stores.locale,framework,React),
      useTranslationLimit:observe(stores.limit,framework,React)};
  }];
}

it('TranslationBody translates display text and switches to its original without another request',async()=>{
  const [,props]=bodyProps();
  const result=await both(OriginalBody,TranslationBody,props,[
    ['translated',settle()],['original',clickText(en.original)],['translation',clickText(en.translation)],
  ],{svelte:{context:kit.context}});
  same(result);
  expect(JSON.stringify(result[0][1].root)).toContain('google:zh:Original paragraph');
  expect(result[0].at(-1).log).toHaveLength(1);
});

it('TranslationBody follows provider, locale and explicit language changes and grows with running text',async()=>{
  const [stores,props]=bodyProps();
  settled(['limit'],await both(OriginalBody,TranslationBody,props,[
    ['first',settle()],
    ['bing ja',async({dispatch})=>dispatch(()=>stores.preferences.set({provider:'bing',targetLanguage:'ja'}))],['b',settle()],
    ['locale en',async({dispatch})=>dispatch(()=>stores.locale.set({active:'en',locales:[],revision:1}))],['c',settle()],
    ['auto',async({dispatch})=>dispatch(()=>stores.preferences.set({provider:'bing',targetLanguage:'auto'}))],['d',settle()],
    ['running',async({update})=>update({text:'Original paragraph\n\nSecond',running:true})],['e',settle()],
    ['done',async({update})=>update({running:false})],['f',settle()],
    ['limit',async({dispatch})=>dispatch(()=>stores.limit.set(5))],['g',settle()],
  ],{svelte:{context:kit.context}}));
});

it('TranslationBody shows a generic failure with original text and retries only on the reader action',async()=>{
  const [,props]=bodyProps({results:[new Error('secret request text')]});
  const result=await both(OriginalBody,TranslationBody,props,[
    ['failed',settle()],['retry',clickText(en.retry)],['retried',settle()],
  ],{svelte:{context:kit.context}});
  same(result);
  expect(JSON.stringify(result[0][1].root)).not.toContain('secret request text');
});

it('TranslationBody shows the pending spinner while a request runs',async()=>{
  let release;
  const [,props]=bodyProps({results:[()=>new Promise(r=>{release=()=>r('done');})]});
  same(await both(OriginalBody,TranslationBody,props,[
    ['pending',settle(2)],['release',async()=>{release();}],['released',settle()],
  ],{svelte:{context:kit.context}}));
});

function settingsProps(publish,providers=['bing','google']) {
  const scopes=[];
  return [scopes,(framework,log,React)=>{
    const scope=stubConfigForm();
    if(publish) scope.publish(publish);
    scopes.push(scope);
    const form=framework==='react'?new OriginalForm(scope.scope):new TranslationPreferencesForm(scope.scope);
    const {hooks,...actions}=form.inject();
    return {view:'page',...actions,t,refreshProviders:()=>log.push('refreshProviders'),
      useAvailableProviders:observe(store(providers),framework,React),
      useTranslationForm:observe(hooks.translationForm,framework,React)};
  }];
}
const READY={status:'ready',value:{provider:'bing',targetLanguage:'auto'},base:{provider:'bing',targetLanguage:'auto'},user:{},writable:true,revision:7};

it('TranslationSettings stages provider and language together, rejects malformed codes, and resets the language',async()=>{
  const [scopes,props]=settingsProps(READY);
  const result=await both(OriginalSettings,TranslationSettings,props,withValues([
    ['provider',async api=>choose('select','google')(api)],
    ['bad language',async api=>typeInto('input','invalid code!')(api)],
    ['good language',async api=>typeInto('input','zh-Hant')(api)],
    ['save',clickText(en.save??'Save')],['saved',settle()],
    ['ja',async api=>typeInto('input','ja')(api)],
    ['reset',async api=>{api.dispatch(()=>[...api.queryAll('button')].filter(b=>b.textContent===en.reset).at(-1)?.click());}],
  ]));
  same(result);
  expect(scopes[0].mutate.mock.calls).toEqual(scopes[1].mutate.mock.calls);
  expect(scopes[0].mutate).toHaveBeenCalled();
});

for(const [label,publish,providers] of [
  ['unavailable',undefined],
  ['read-only',{status:'ready',value:{provider:'bing',targetLanguage:'auto'}}],
  ['overridden paid provider missing from the list',{status:'ready',value:{provider:'deepseek-account',targetLanguage:'fr'},
    base:{provider:'bing',targetLanguage:'auto'},user:{provider:'deepseek-account',targetLanguage:'fr'},writable:true,revision:3},['bing','google']],
]) it(`TranslationSettings ${label}`,async()=>{
  const [,props]=settingsProps(publish,providers);
  same(await both(OriginalSettings,TranslationSettings,props,withValues([
    ['reset buttons',async api=>{for(const b of api.queryAll('button')) if(b.textContent===en.reset) api.dispatch(()=>b.click());}],
    ['discard',async api=>{const b=[...api.queryAll('button')].find(x=>x.textContent===en.discard);if(b) api.dispatch(()=>b.click());}],
  ])));
});

it('TranslationSettings keeps both control ids while the form becomes unavailable and available again',async()=>{
  const [scopes,props]=settingsProps(READY);
  const ids={react:[],svelte:[]};
  const readIds=async({query,framework})=>{
    ids[framework].push({provider:query('select')?.id,label:query('label')?.getAttribute('for'),language:query('input')?.id});
  };
  const publish=next=>async({dispatch,framework})=>dispatch(()=>scopes[framework==='react'?0:1].publish(next));
  same(await both(OriginalSettings,TranslationSettings,props,[
    ['ids',readIds],['unavailable',publish({status:'unavailable'})],['available',publish(READY)],['ids again',readIds],
  ]));
  for(const framework of ['react','svelte']) {
    const [before,after]=ids[framework];
    expect(before.provider).toBeTruthy();expect(before.language).toBeTruthy();
    expect(before.provider).not.toBe(before.language);
    expect(before.label).toBe(before.provider);
    expect(after).toEqual(before);
  }
});
