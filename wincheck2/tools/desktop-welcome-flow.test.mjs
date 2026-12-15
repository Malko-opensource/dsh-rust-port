import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {runInNewContext} from 'node:vm';
import {welcomeFlowFiles,welcomeFlowSources} from './desktop-welcome-flow.mjs';

const read=path=>readFileSync(new URL('../'+path, import.meta.url), 'utf8');
const sources=()=>new Map(welcomeFlowSources.map(path=>[path,read('upstream/adapters/'+path)]));

test('native onboarding geometry, public bridge and focus callback regenerate from the primary Electron sources',()=>{
  for(const [path,bytes] of welcomeFlowFiles(sources())) assert.equal(read(path),bytes);
  const main=welcomeFlowSources[0];
  for(const [oldText,newText] of [
    ['!enteredWorkspace && needsWelcome','enteredWorkspace && needsWelcome'],
    ['width < 960','width > 960'],
    ['return (await readWelcomeState()).hasApiKey','return true'],
  ]){
    const inputs=sources();const original=inputs.get(main);
    assert.ok(original.includes(oldText));
    inputs.set(main,original.replace(oldText,newText));
    assert.throws(()=>welcomeFlowFiles(inputs),/Unsupported/);
  }
});

test('entering a workspace focuses the body without changing the tabindex the document owned',()=>{
  for(const previous of [null,'0','-1','5']){
    const attrs=new Map(previous===null?[]:[['tabindex',previous]]);
    let focusses=0;
    const body={getAttribute:key=>attrs.get(key)??null,removeAttribute:key=>attrs.delete(key),
      setAttribute:(key,value)=>attrs.set(key,value),set tabIndex(value){attrs.set('tabindex',String(value));},
      focus(options){assert.equal(options.preventScroll,true);assert.equal(attrs.get('tabindex'),'-1');++focusses;}};
    runInNewContext(read('desktop/src/welcome_focus.js'),{document:{body}});
    assert.equal(focusses,1);assert.equal(attrs.get('tabindex')??null,previous);
  }
});

test('only an owned top-level primary page sends the read and ordered resize commands',async()=>{
  for (const [pathname,frame,authorized] of [['/',false,true],['/index.html',false,true],['/welcome.html',false,false],['/',true,false]]) {
    const calls=[];const window={__DSH_BOOT_DOCUMENT_ID__:'page',__TAURI_INTERNALS__:{async invoke(name,args){calls.push([name,{...args}]);return name==='shell_onboarding_api_key';}}};
    window.top=frame?{}:window;
    runInNewContext(read('desktop/src/onboarding_bridge.js')+'("proof");',{window,location:{pathname},console});
    if(!authorized){assert.equal(window.dshOnboarding,undefined);continue;}
    assert.equal(await window.dshOnboarding.hasApiKey(),true);
    window.dshOnboarding.setActive(true);window.dshOnboarding.setActive(false);
    await new Promise(resolve=>setImmediate(resolve));
    assert.deepEqual(calls,[
      ['shell_onboarding_api_key',{token:'proof',documentId:'page'}],
      ['shell_onboarding_active',{token:'proof',documentId:'page',active:true}],
      ['shell_onboarding_active',{token:'proof',documentId:'page',active:false}],
    ]);
  }
});
