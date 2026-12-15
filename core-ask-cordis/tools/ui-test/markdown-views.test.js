import {readFileSync} from 'node:fs';
import {it,expect} from 'vitest';
import {flushSync,tick} from 'svelte';
import Markdown from '../../app/src/markdown/Markdown.svelte';
import {mountComponent} from './mount.svelte.js';
import {serialize,CORPUS} from './markdown-corpus.js';
import {markdownLabels as labels} from '../../upstream/adapters/packages/client/ui-primitives/tests/labels.client.ts';

const fixtures=new URL('../../upstream/adapters/packages/client/ui-primitives/tests/fixtures/markdown-dom/',import.meta.url);
const moduleClass=/_[A-Za-z][\w-]*?_[a-f0-9]{6,}(?=[ "])/g;
// CSS module hashes depend on the checkout-relative stylesheet path.
// Keep the selector name, order and every other attribute in the comparison.
function normalizeClasses(text) {
  return text.replace(/class="[^"]*"/g,attr=>attr.replace(moduleClass,name=>name.replace(/_[a-f0-9]{6,}$/,'')));
}
for(const [name,text] of Object.entries(CORPUS)) for(const phase of ['streaming','settled']) {
  it.runIf(process.platform==='win32')(name+' '+phase+' matches the pinned product DOM',async()=>{
    const target=document.body.appendChild(document.createElement('div'));
    const view=mountComponent(Markdown,target,{text,streaming:phase==='streaming',labels});
    try {
      await tick();flushSync();
      const tree=target.cloneNode(true);
      const walker=document.createTreeWalker(tree,NodeFilter.SHOW_COMMENT);
      const anchors=[];
      while(walker.nextNode()) anchors.push(walker.currentNode);
      for(const anchor of anchors) anchor.remove();
      const actual=[...tree.children].map(node=>serialize(node,'',false)).join('');
      const recorded=readFileSync(new URL(name+'.'+phase+'.txt',fixtures),'utf8');
      expect(normalizeClasses(actual).trimEnd()).toBe(normalizeClasses(recorded).trimEnd());
    } finally {await view.destroy();target.remove();}
  });
}

it.runIf(process.platform==='win32')('keeps committed blocks mounted as the tail grows, resets and settles',async()=>{
  const target=document.body.appendChild(document.createElement('div'));
  const prefix='# Title\n\nFirst **paragraph**\n\nNext\n\n';
  const view=mountComponent(Markdown,target,{text:prefix+'Tail',streaming:true,labels});
  try {
    const heading=target.querySelector('h1');
    view.update({text:prefix+'Tail grows'});
    expect(target.querySelector('h1')).toBe(heading);
    view.update({streaming:false});
    expect(target.querySelector('h1')).toBe(heading);
    view.update({text:'<b>raw</b>\n\n$z$'});
    expect(target.querySelector('b')).toBeNull();
    expect(target.querySelector('.katex')).toBeTruthy();
    view.update({streaming:true,text:'### New'});
    expect(target.querySelector('h1')).toBeNull();
    expect(target.querySelector('h3')?.textContent).toBe('New');
  } finally {await view.destroy();target.remove();}
});

