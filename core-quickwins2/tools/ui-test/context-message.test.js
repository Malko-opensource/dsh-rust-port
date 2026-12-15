import React,{act} from 'react';
import {createRoot} from 'react-dom/client';
import {flushSync} from 'svelte';
import {expect,it} from 'vitest';
import {contextBody} from '../../upstream/adapters/packages/client/ui-chat/src/client/chat/ContextBody.tsx';
import {en} from '../../app/src/ported/packages/client/ui-chat/src/client/locale.ts';
import ContextMessage from '../../app/src/markdown/ContextMessage.svelte';
import {mountComponent} from './mount.svelte.js';

const t=(key,args={})=>en[key].replace(/\{(\w+)\}/g,(token,k)=>k in args?String(args[k]):token);
const examples=[
  [{form:'instructions',changes:[{action:'set',path:'notes.md',digest:'x'}]},'instructions'],
  [{form:'catalog',entries:Array.from({length:205},(_,n)=>({name:'item '+n,description:String(n)}))},'catalog'],
  [{form:'snapshot',sections:[{name:'workspace',text:'Folder'}]},'snapshot'],
  [{form:'notice',summary:'Updated'},'notice'],
  [{form:'relay',senderSessionId:'peer'},'relay'],
  [{form:'recall',references:[{label:'Saved',retainedMessages:2,omittedMessages:1,truncated:true}]},'recall'],
  [{form:'notice'},null],
  [{form:'recall',references:[{label:'Saved'}]},null],
  [{form:'newer'},null],
];
const shape=node=>[node.tagName,[...node.attributes].filter(a=>a.name!=='class').map(a=>[a.name,a.value]).sort(),
  node.textContent,[...node.children].map(shape)];

it.runIf(process.platform==='win32')('replays all durable context forms against the original body through one transcript disclosure',async()=>{
  const a=document.body.appendChild(document.createElement('div')),b=document.body.appendChild(document.createElement('div'));
  const previous=globalThis.IS_REACT_ACT_ENVIRONMENT;globalThis.IS_REACT_ACT_ENVIRONMENT=true;
  const root=createRoot(a);
  const content=[{type:'text',text:'before'},{type:'text',text:' joined'},
    {type:'foreign',label:'other'},{type:'text',text:'after'}];
  let view;
  try {
    for(const [input,expected] of examples){
      const props={content,source:{kind:'fixture',...input},t};
      if(!view){
        view=mountComponent(ContextMessage,b,props);
        expect(b.querySelector('[data-context-injection-body]')).toBeNull();
        flushSync(()=>b.querySelector('button').click());
      }else view.update(props);
      const reference=contextBody(input.form==='newer'?null:input.form,props);
      expect(reference.rendered).toBe(expected);
      act(()=>root.render(reference.body));
      const body=b.querySelector('[data-context-injection-body]');
      expect(body.getAttribute('data-context-form')).toBe(expected);
      expect([...body.children].map(shape)).toEqual([...a.children].map(shape));
      if(expected==='catalog')expect(body.querySelectorAll('[data-context-entries] li')).toHaveLength(200);
    }
    const unknown=a.querySelector('button'),copy=b.querySelector('[data-context-injection-body] button');
    act(()=>unknown.click());flushSync(()=>copy.click());
    expect(b.querySelector('[data-context-injection-body]').textContent).toBe(a.textContent);
    flushSync(()=>b.querySelector('button[aria-expanded=true]').click());
    expect(b.querySelector('[data-context-injection-body]')).toBeNull();
    view.update({content:[{type:'tool-addition',toolName:'example'}]});
    expect(b.querySelector('button')).toBeNull();
    expect(b.textContent).toContain('example');
  }finally{
    act(()=>root.unmount());await view?.destroy();a.remove();b.remove();globalThis.IS_REACT_ACT_ENVIRONMENT=previous;
  }
});
