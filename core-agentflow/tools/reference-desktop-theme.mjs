import assert from 'node:assert/strict';
import {mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {tmpdir} from 'node:os';
import {runInNewContext} from 'node:vm';
import {JSDOM} from 'jsdom';
import {evaluateDeclarations} from './reference-declarations.mjs';
import {themeSettingsPath,themeBootPath,themePreloadPath} from './desktop-theme.mjs';

function page(systemDark) {
  const dom = new JSDOM('<html><head></head><body></body></html>',{runScripts:'outside-only'});
  const media = new dom.window.EventTarget();
  media.matches=systemDark;
  dom.window.matchMedia=()=>media;
  return {dom,doc:dom.window.document,media};
}
function snapshot(doc) {
  return {
    source:doc.documentElement.dataset.dsThemeSource,
    dark:doc.body.hasAttribute('data-ds-dark-theme'),
    variables:doc.body.style.cssText,
    css:doc.head.querySelector('style')?.textContent,
  };
}
const tick = () => new Promise(resolve=>setImmediate(resolve));

async function comparePage(original, bootstrap, config, dark, delayed) {
  const a=page(dark), b=page(dark);
  try {
    const roles=['text','code','terminal'];
    const sizes=Object.fromEntries(roles.map(role=>[role,config[{text:'fontSize',code:'codeFontSize',terminal:'terminalFontSize'}[role]]]));
    const families=Object.fromEntries(roles.map(role=>[role,config[role+'FontFamily']]));
    const rows=original(config.preference,sizes,families);
    for (const row of rows) {
      if (row.kind==='style') {
        const style=a.doc.createElement('style'); style.textContent=row.text; a.doc.head.append(style);
      } else { assert.equal(row.placement,'body'); a.dom.window.eval(row.text); }
    }
    if (delayed) { b.doc.head.remove(); b.doc.body.remove(); }
    b.dom.window.eval(bootstrap)(config);
    if (delayed) {
      b.doc.documentElement.prepend(b.doc.createElement('head')); await tick();
      assert.equal(b.doc.head.querySelector('style')?.textContent,a.doc.head.querySelector('style')?.textContent);
      b.doc.documentElement.append(b.doc.createElement('body')); await tick();
    }
    assert.deepEqual(snapshot(b.doc),snapshot(a.doc));
    b.media.matches=!dark; b.media.dispatchEvent(new b.dom.window.Event('change'));
    assert.equal(snapshot(b.doc).dark,config.preference==='system'?!dark:config.preference==='dark');
  } finally { a.dom.window.close(); b.dom.window.close(); }
}

async function compareBridge(adapted, bridge, loading) {
  const left=page(false), right=page(false), calls=[[],[]];
  try {
    for (const x of [left,right]) {
      // Avoid the test document's automatic ready event before installing either observer.
      await tick();
      Object.defineProperty(x.doc,'readyState',{value:loading?'loading':'complete',configurable:true});
      x.doc.documentElement.setAttribute('data-ds-theme-source','dark');
    }
    const env={document:left.doc,window:left.dom.window,MutationObserver:left.dom.window.MutationObserver,
      ipcRenderer:{send:(_channel,value)=>calls[0].push(value)},DESKTOP_IPC:{nativeThemeSet:'test'}};
    evaluateDeclarations(adapted,{[themePreloadPath]:['THEME_SOURCE_ATTRIBUTE','syncNativeTheme']},env);
    env.syncNativeTheme();
    const script=bridge.replace('export function syncNativeTheme','function syncNativeTheme');
    const attach=right.dom.window.eval('(function(){\n'+script+'\nreturn syncNativeTheme;})()');
    const stop=attach(value=>calls[1].push(value));
    if (loading) {
      assert.deepEqual(calls,[[],[]]);
      for (const x of [left,right]) x.dom.window.dispatchEvent(new x.dom.window.Event('DOMContentLoaded'));
    }
    for (const value of ['dark','system',null,'system','light','custom']) {
      for (const x of [left,right]) {
        if (value===null) x.doc.documentElement.removeAttribute('data-ds-theme-source');
        else x.doc.documentElement.setAttribute('data-ds-theme-source',value);
      }
      await tick();
      assert.deepEqual(calls[1],calls[0]);
    }
    stop();
    right.doc.documentElement.setAttribute('data-ds-theme-source','system');
    await tick();
    assert.deepEqual(calls[1],['dark','system','light','custom']);
  } finally { left.dom.window.close(); right.dom.window.close(); }
}

export async function compareDesktopTheme(adapted, run) {
  const ref={};
  evaluateDeclarations(adapted,{
    [themeSettingsPath]:['FONT_SIZE_FIELD','FONT_SIZE_MIN','FONT_SIZE_MAX','DEFAULT_FONT_SIZE','FONT_ROLES',
      'FONT_SIZE_SPECS','DEFAULT_FONT_SIZES','DEFAULT_PREFERENCE','FONT_FAMILY_FIELDS','fontFamilyVariable',
      'GENERIC_FAMILIES','normalizeFontFamily'],
    [themeBootPath]:['LIGHT_BACKGROUND','DARK_BACKGROUND','bootThemeStyle','bootThemeBodyScript','bootThemeInjections'],
  },ref);
  const defaults=runInNewContext('Object.fromEntries([["preference",DEFAULT_PREFERENCE],...FONT_ROLES.flatMap(role=>[[FONT_SIZE_SPECS[role].field,DEFAULT_FONT_SIZES[role]],[FONT_FAMILY_FIELDS[role],""]])])',ref);
  const defaultsPlain=JSON.parse(JSON.stringify(defaults));
  const fixed={preference:'dark',fontSize:22,codeFontSize:16,terminalFontSize:10,textFontFamily:'  My   Font, sans-serif ',
    codeFontFamily:'Foo"bar, <example>, MONOSPACE',terminalFontFamily:"A\\B, emoji"};
  const root=mkdtempSync(join(tmpdir(),'ported-theme-'));
  const bootstrap=readFileSync(new URL('../desktop/src/theme_boot.js',import.meta.url),'utf8');
  const bridge=readFileSync(new URL('../app/src/native-theme.js',import.meta.url),'utf8');
  try {
    const scenarios=[
      {raw:{},want:defaultsPlain,id:'ui-theme',native:'system'},
      {raw:fixed,want:fixed,id:'ui-theme',native:'dark'},
      {raw:{preference:'light'},want:{...defaultsPlain,preference:'light'},id:'ui-theme',native:'light'},
      {raw:fixed,want:fixed,id:'secondary-theme',native:'system'},
      {raw:fixed,want:null,id:'ui-theme',disabled:true,native:'system'},
      {raw:{preference:'other'},want:null,id:'ui-theme',native:'system'},
    ];
    const homes=scenarios.map(({raw,id,disabled},i)=>{
      const home=join(root,String(i)), profile=join(home,'profiles','desktop');
      mkdirSync(profile,{recursive:true});
      writeFileSync(join(profile,'package.json'),JSON.stringify({dsh:{profile:{bundles:[]}}}));
      writeFileSync(join(profile,'cordis.patch.yml'),JSON.stringify([{insert:[
        {id:'settings',name:'@deepseek-ai/dsh-settings'},
        {id,name:'@deepseek-ai/dsh-client-ui-theme',disabled,config:raw},
      ]}]));
      return home;
    });
    const states=run(homes);
    assert.deepEqual(states,scenarios.map(s=>({native:s.native,document:s.want})));
    let documents=0;
    for (const {document:config} of states.slice(0,3))
      for (const dark of [false,true]) for (const delayed of [false,true]) {
        await comparePage(ref.bootThemeInjections,bootstrap,config,dark,delayed); documents++;
      }
    for (const ready of [false,true]) await compareBridge(adapted,bridge,ready);
    return {profiles:states.length,documents,observers:2};
  } finally { rmSync(root,{recursive:true,force:true}); }
}
