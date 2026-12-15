import assert from 'node:assert/strict';
import test from 'node:test';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {compile} from 'svelte/compiler';
import {controlledSlotMenu,guideMoreMenu,guideBodyPath} from './controlled-slot-menu.mjs';
import {popupTree} from './popup-hooks.mjs';

const source=`import {useState as useToggle} from 'react';
import {Menu as Popup} from '@deepseek-ai/dsh-client-ui-primitives/client';
import css from './Owner.module.css';
function Actions({renderSlot, rows, title}){
  const [visible,change]=useToggle(false);
  const hide=()=>change(false);
  return <Popup open={visible} onClose={hide} portal anchor={<button type="button" className={css.trigger}
    aria-label={title} aria-expanded={visible} onClick={()=>{change(previous=>!previous)}}/>}>
    {renderSlot('owner.actions',{rows,hide})}
  </Popup>
}`;
const target='app/src/Actions.svelte';
function convert(s){return controlledSlotMenu(popupTree('Owner.tsx',s),{name:'Actions',path:'pkg/Owner.tsx',target});}
test('controlled menus replay their original state binding, eager request and native trigger',()=>{
  const code=convert(source);
  for(const generate of ['client','server']) compile(code,{filename:target,generate});
  assert.match(code,/import Popup from ".\/primitives\/Menu.svelte"/);
  assert.match(code,/request: renderSlot\('owner.actions', \{ rows, hide \}\)/);
  assert.match(code,/change\(previous => !previous\)/);
  assert.match(code,/aria-expanded=\{visible\}/);
});
test('unproven state owners, callbacks, render effects and slot arguments fail closed',()=>{
  for(const [a,b] of [["from 'react'","from 'other'"],['const hide','sideEffect(); const hide'],
    ['previous=>!previous','previous=>previous'],['className={css.trigger}','className={title()}'],
    ['{rows,hide}','{...rows,hide}'],['onClose={hide}','onClose={renderSlot}']]){
    assert.throws(()=>convert(source.replace(a,b)),/Unmapped popup conversion/);
  }
});


test('the published Guide menu replays byte for byte from the pinned GuideBody source',()=>{
  const pinned=readFileSync(new URL('../upstream/adapters/'+guideBodyPath,import.meta.url));
  assert.equal(createHash('sha1').update('blob '+pinned.byteLength+'\0').update(pinned).digest('hex'),
    'b3ba4564d94289dfe53e6b6bb11ceed4698f1189');
  const target='app/src/GuideMoreMenu.svelte',result=guideMoreMenu(pinned);
  assert.equal(result,readFileSync(new URL('../'+target,import.meta.url),'utf8'));
  for(const generate of ['client','server'])compile(result,{filename:target,generate});
  const changed=guideMoreMenu(pinned.toString().replace("renderSlot('sidebar.right.tab.guide.actions',","renderSlot('guide.alternate',"));
  assert.match(changed,/request: renderSlot\('guide\.alternate',/);
});
