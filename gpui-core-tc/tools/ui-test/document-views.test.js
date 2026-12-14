import React,{act} from 'react';
import {createRoot} from 'react-dom/client';
import {tick} from 'svelte';
import {expect,it} from 'vitest';
import {mountComponent} from './mount.svelte.js';
import {TextBody as OriginalText} from '../../upstream/adapters/packages/client/ui-sidebar-documentpreview/src/client/text/TextBody.tsx';
import {FrontmatterFields as OriginalFields} from '../../upstream/adapters/packages/client/ui-sidebar-documentpreview/src/client/markdown/frontmatter-fields.tsx';
import Text from '../../app/src/documents/TextBody.svelte';
import Fields from '../../app/src/documents/FrontmatterFields.svelte';
import Summary from '../../app/src/documents/SummaryPreview.svelte';
import Title from '../../app/src/documents/SummaryTitle.svelte';
import {createRawSnippet} from 'svelte';

const windows=it.runIf(process.platform==='win32');
function original(Component,host,initial) {
  globalThis.IS_REACT_ACT_ENVIRONMENT=true;
  const root=createRoot(host);
  let props={...initial};
  const update=patch=>act(()=>{props={...props,...patch};root.render(React.createElement(Component,props));});
  update({});
  return {update,destroy:()=>act(()=>root.unmount())};
}
const navigation=params=>()=>({tab:{navigation:{params}}});
const page=(offset,text,lines)=>({offset,text,lines});
const text=(...pages)=>({kind:'text',pages,text:pages.map(p=>p.text).join('\n'),eof:true});

for(const [platform,mount,component] of [['original',original,OriginalText],['Svelte',mountComponent,Text]]){
  windows(platform+' keeps source-line nodes across page changes and moves the requested target',async()=>{
    const host=document.body.appendChild(document.createElement('div'));
    const first=page(1,'first\n',2);
    const view=mount(component,host,{content:text(first),useTabInfo:navigation({line:2})});
    try {
      const row=n=>host.querySelector('[data-textpreview-line="'+n+'"]');
      const retained=row(1);
      expect(retained.textContent).toBe('first\n');
      expect(row(2).textContent).toBe('\n');
      expect(row(2).getAttribute('data-textpreview-target')).toBe('2');
      await view.update({content:text(first,page(3,'third',1),page(4,'',0)),useTabInfo:navigation({line:3})});
      expect(row(1)).toBe(retained);
      expect(row(2).hasAttribute('data-textpreview-target')).toBe(false);
      expect(row(3).getAttribute('data-textpreview-target')).toBe('3');
      expect(row(4)).toBeNull();
      await view.update({content:{kind:'bytes',data:new Uint8Array()}});
      expect(host.querySelector('[data-textpreview-plain]')).toBeNull();
    } finally {await view.destroy();host.remove();}
  });
}

for(const [platform,mount,component] of [['original',original,OriginalFields],['Svelte',mountComponent,Fields]]){
  windows(platform+' preserves authored YAML values, an invalid mapping fallback, and empty metadata',async()=>{
    const host=document.body.appendChild(document.createElement('div'));
    const fallback=platform==='original'?React.createElement('pre',null,'verbatim'):
      createRawSnippet(()=>({render:()=>'<pre>verbatim</pre>'}));
    const view=mount(component,host,{source:'name: pencil\nscale: 1.0\nsteps: [one, two]',fallback});
    try {
      expect([...host.querySelectorAll('dt')].map(el=>el.textContent)).toEqual(['name','scale','steps']);
      expect([...host.querySelectorAll('dd')].map(el=>el.textContent)).toEqual(['pencil','1.0','[one, two]']);
      await view.update({source:'broken: ['});
      expect(host.querySelector('pre')?.textContent).toBe('verbatim');
      await view.update({source:'- one'});
      expect(host.querySelector('pre')?.textContent).toBe('verbatim');
      await view.update({source:''});
      expect(host.textContent).toBe('');
    } finally {await view.destroy();host.remove();}
  });
}

windows('summary tab renders supplied Markdown and expires on navigation without a summary',async()=>{
  const host=document.body.appendChild(document.createElement('div'));
  const view=mountComponent(Summary,host,{t:key=>key,useTabInfo:navigation({summaryMarkdown:'## Recorded summary'})});
  try {
    await tick();
    const region=host.querySelector('section[aria-label="summary.title"]');
    expect(region.querySelector('h2')?.textContent).toBe('Recorded summary');
    await view.update({useTabInfo:navigation({summaryMarkdown:''})});
    expect(region.querySelector('[role="status"]')).toBeNull();
    for(const params of [undefined,{line:1}]){
      await view.update({useTabInfo:navigation(params)});
      expect(region.querySelector('[role="status"]')?.textContent).toBe('summary.expired');
    }
  } finally {await view.destroy();host.remove();}
});
windows('summary title uses the Markdown glyph and localized title',async()=>{
  const host=document.body.appendChild(document.createElement('div'));
  const view=mountComponent(Title,host,{t:key=>key});
  try {
    expect(host.textContent).toBe('summary.title');
    expect(host.querySelector('svg[width="16"] [data-file-type-mark]')).toBeTruthy();
  } finally {await view.destroy();host.remove();}
});

