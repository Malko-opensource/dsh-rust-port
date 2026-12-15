import React, {act} from 'react';
import {createRoot} from 'react-dom/client';
import {createRawSnippet,flushSync} from 'svelte';
import {afterEach,beforeAll,describe,expect,it} from 'vitest';
import {mountComponent} from './mount.svelte.js';
import * as publicControls from '../../app/src/ported/packages/client/ui-primitives/src/client/index.ts';
import SearchField from '../../app/src/primitives/SearchField.svelte';
import ModelInputTypes from '../../app/src/ported/packages/client/ui-settings-models/src/client/ModelInputTypes.svelte';
import {ModelInputTypes as OriginalModel} from '../../upstream/adapters/packages/client/ui-settings-models/src/client/ModelInputTypes.tsx';

const sources=import.meta.glob('../../upstream/adapters/packages/client/ui-primitives/src/client/{Button,Checkbox,Switch,InspectButton,Tag,Pill,SearchField,RiskConfirmation,SegmentedTabs,UserMessageBubble}.tsx',{eager:true});
const original={ModelInputTypes:OriginalModel};
for(const [path,module] of Object.entries(sources)) {
  const name=path.split('/').at(-1).replace('.tsx','');
  original[name]=module[name];
}
const port={...publicControls,SearchField,ModelInputTypes};
const cleanup=[];
beforeAll(()=>{globalThis.IS_REACT_ACT_ENVIRONMENT=true;});
afterEach(async()=>{
  try {while(cleanup.length) await cleanup.pop()();} finally {document.body.replaceChildren();}
});

for(const [framework,components] of [['React',original],['Svelte',port]]) describe(framework+' control contracts',()=>{
  const react=framework==='React';
  const dispatch=fn=>react?act(fn):flushSync(fn);
  function open(name,props) {
    const target=document.createElement('form');
    document.body.append(target);
    const Component=components[name];
    let instance;
    if(react) {
      const root=createRoot(target);
      let current={...props};
      instance={
        update(next) {current={...current,...next};act(()=>root.render(React.createElement(Component,current)));},
        destroy() {act(()=>root.unmount());}
      };
      instance.update({});
    } else instance=mountComponent(Component,target,props);
    let live=true;
    async function destroy() {
      if(!live) return;
      live=false;
      await instance.destroy();
      target.remove();
    }
    cleanup.push(destroy);
    return {target,update:instance.update,destroy};
  }

  it('uses only the accepted checkbox value, including the original native reset default',()=>{
    const requested=[];
    const app=open('Checkbox',{label:'사용',checked:true,onChange:v=>requested.push(v),modalAutofocus:true});
    const input=app.target.querySelector('input');
    expect([input.checked,input.defaultChecked,input.hasAttribute('data-modal-autofocus')]).toEqual([true,true,true]);
    dispatch(()=>{app.target.querySelector('label').click();});
    expect(requested).toEqual([false]);
    expect(input.checked).toBe(true);
    app.update({onChange:v=>app.update({checked:v})});
    dispatch(()=>{input.click();});
    expect([input.checked,input.defaultChecked]).toEqual([false,true]);
    dispatch(()=>{app.target.reset();});
    expect(input.checked).toBe(true);
    app.update({disabled:true,modalAutofocus:false});
    dispatch(()=>{input.click();});
    expect(input.hasAttribute('data-modal-autofocus')).toBe(false);
    expect(requested).toEqual([false]);
  });

  it('restores rejected search edits and detaches the replaced ref',async()=>{
    const values=[], refs=[];
    class Box {current=null;}
    const rootRef=new Box();
    const app=open('SearchField',{value:'first',placeholder:'찾기','aria-label':'검색',role:'searchbox',rootRef,
      inputRef:node=>{refs.push(node);return ()=>refs.push('detach');},onChange:v=>values.push(v),onClear:()=>values.push('clear')});
    const input=app.target.querySelector('input');
    expect(rootRef.current).toBe(input.closest('[data-search-field]'));
    expect(refs).toEqual([input]);
    const nativeSet=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set;
    dispatch(()=>{nativeSet.call(input,'new');input.dispatchEvent(new Event('input',{bubbles:true}));});
    expect(values).toEqual(['new']);
    expect(input.value).toBe('first');
    const nextRef=new Box();
    app.update({value:'accepted',inputRef:nextRef,clearLabel:'지우기'});
    expect([input.value,input.defaultValue]).toEqual(['accepted','accepted']);
    expect(refs).toEqual([input,'detach']);
    expect(nextRef.current).toBe(input);
    const outside=()=>values.push('outside');
    document.addEventListener('click',outside);
    try {dispatch(()=>{app.target.querySelector('button').click();});} finally {document.removeEventListener('click',outside);}
    expect(values).toEqual(['new','clear']);
    app.update({clearLabel:undefined});
    expect(app.target.querySelector('button')).toBeNull();
    await app.destroy();
    expect([nextRef.current,rootRef.current]).toEqual([null,null]);
  });

  it('takes switch focus on mount and uses the latest enabled handler',()=>{
    const values=[];
    const app=open('Switch',{label:'상태',checked:false,autoFocus:true,describedBy:'help',onChange:v=>values.push(v)});
    const button=app.target.querySelector('button');
    expect(document.activeElement).toBe(button);
    expect(button.getAttribute('aria-describedby')).toBe('help');
    dispatch(()=>{button.click();});
    expect(button.getAttribute('aria-checked')).toBe('false');
    app.update({checked:true,onChange:v=>values.push(['new',v])});
    dispatch(()=>{button.click();});
    app.update({disabled:true});
    dispatch(()=>{button.click();});
    expect(values).toEqual([true,['new',false]]);
  });

  it('preserves keyed tab identity and changes keyboard focus before requesting selection',()=>{
    const items=['a','b','c'].map(value=>({value,id:'tab-'+value,panelId:'panel-'+value,label:value}));
    const requests=[];
    const app=open('SegmentedTabs',{items,value:'a',label:'목록',onChange:v=>requests.push([v,document.activeElement.id])});
    const first=app.target.querySelector('#tab-a');
    const last=app.target.querySelector('#tab-c');
    first.focus();
    const key=new KeyboardEvent('keydown',{key:'ArrowLeft',bubbles:true,cancelable:true});
    dispatch(()=>{first.dispatchEvent(key);});
    expect(key.defaultPrevented).toBe(true);
    expect(requests).toEqual([['c','tab-c']]);
    expect(first.tabIndex).toBe(0);
    app.update({items:[items[2],items[0],items[1]],value:'c'});
    expect(app.target.querySelector('[role=tab]')).toBe(last);
    expect([last.tabIndex,last.getAttribute('aria-controls'),last.getAttribute('aria-selected')]).toEqual([0,'panel-c','true']);
    expect(first.tabIndex).toBe(-1);
  });

  it('exposes the original interaction and content of button, tag, pill, inspector and bubble',async()=>{
    const events=[];
    const child=react?React.createElement('em',null,'둘'):createRawSnippet(()=>({render:()=>'<em>둘</em>'}));
    const btn=open('Button',{variant:'outline',type:'reset',title:'설정',style:{paddingLeft:2,opacity:0.75},icon:'+',children:['하나',false,child],
      ref:node=>{events.push(node?'mount':'unmount');},onClick:()=>events.push('click')});
    const button=btn.target.querySelector('button');
    expect([button.type,button.title,button.textContent,button.style.paddingLeft,button.style.opacity]).toEqual(['reset','설정','+하나둘','2px','0.75']);
    dispatch(()=>{button.click();});
    await btn.destroy();
    expect(events).toEqual(['mount','click','unmount']);
    const tag=open('Tag',{tone:'warning',children:42});
    expect(tag.target.querySelector('[data-tone=warning]').textContent).toBe('42');
    const pill=open('Pill',{id:'test',children:'한 개'});
    expect(pill.target.querySelector('span').id).toBe('');
    pill.update({onClick:()=>events.push('pill')});
    dispatch(()=>{pill.target.querySelector('#test').click();});
    const inspect=open('InspectButton',{label:'자세히',onClick:()=>events.push('inspect')});
    dispatch(()=>{inspect.target.querySelector('button').click();});
    expect(events.slice(-2)).toEqual(['pill','inspect']);
    const bubble=open('UserMessageBubble',{children:child,'data-message':'user',className:'custom'});
    expect(bubble.target.querySelector('div.custom[data-message=user] em').textContent).toBe('둘');
  });

  it('gates confirmation on the owner acknowledgement and preserves cancel and close actions',()=>{
    const calls=[];
    const app=open('RiskConfirmation',{open:false,title:'확인',description:'확인 필요',acknowledgeLabel:'동의',cancelLabel:'취소',closeLabel:'닫기',
      confirmLabel:'실행',acknowledged:false,onAcknowledgedChange:v=>calls.push(v),onCancel:()=>calls.push('cancel'),onConfirm:()=>calls.push('confirm')});
    app.update({open:true});
    const dialog=document.querySelector('[role=dialog]');
    const input=dialog.querySelector('input');
    const buttons=[...dialog.querySelectorAll('button')];
    const confirm=buttons.find(b=>b.textContent==='실행');
    expect(dialog.getAttribute('aria-label')).toBe('확인');
    expect(document.activeElement).toBe(input);
    dispatch(()=>{confirm.click();input.click();});
    expect([confirm.disabled,input.checked,calls]).toEqual([true,false,[true]]);
    app.update({acknowledged:true});
    dispatch(()=>{confirm.click();buttons.find(b=>b.textContent==='취소').click();buttons.find(b=>b.getAttribute('aria-label')==='닫기').click();});
    expect(calls).toEqual([true,'confirm','cancel','cancel']);
    app.update({disabled:true});
    expect([confirm.disabled,input.disabled]).toEqual([true,true]);
    app.update({open:false});
    expect(document.querySelector('[role=dialog]')).toBeNull();
  });

  it.each(['inputModalities','input'])('keeps inherited types and updates only the %s adapter fields',field=>{
    const calls=[];
    const model={unrelated:{id:3},imagePixelBudget:192,imageTargetBytes:32};
    const app=open('ModelInputTypes',{model,field,position:2,disabled:false,fallback:['text','image'],t:k=>k,onChange:next=>calls.push(next)});
    const [text,image]=app.target.querySelectorAll('input');
    expect([text.checked,image.checked]).toEqual([true,true]);
    expect(app.target.querySelector('fieldset').getAttribute('aria-label')).toBe('modelInputTypes 2');
    dispatch(()=>{image.click();});
    const next={...model,[field]:['text']};
    if(field==='inputModalities') {delete next.imagePixelBudget;delete next.imageTargetBytes;}
    expect(calls).toEqual([next]);
    expect(image.checked).toBe(true);
    app.update({model:next});
    expect([text.disabled,image.disabled,image.checked]).toEqual([true,false,false]);
    app.update({disabled:true});
    dispatch(()=>{image.click();});
    expect(calls).toHaveLength(1);
  });
});
