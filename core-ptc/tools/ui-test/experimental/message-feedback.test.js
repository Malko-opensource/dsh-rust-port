// Parity: original ui-message-feedback components (React) vs the Svelte port in app/src/message-feedback.
// Replays the cases of the original's feedback-dialog.client.spec.tsx (10) and message-feedback-actions.client.spec.tsx
// (21), which render React through @testing-library and therefore cannot run against the port in place: each case runs
// on both frameworks with the same props and steps; normalized DOM (portaled Modal and Toasts included) and the
// recorded verb calls must be equal after every step, and the spec's own assertions are checked on the port.
import {afterEach,beforeEach,expect,it,vi} from 'vitest';
import {flushSync} from 'svelte';
import {both,fixed,loadReact,run as render} from './experimental-ui-kit.js';
import {mountComponent} from '../mount.svelte.js';
import {pointer,stubBrowserApis} from './client-ui-voice-input-helpers.js';
import {allByRole,byRole,clickOn,deferred,run,sameRecords,settle} from './permission-presets-kit.js';
import {FeedbackDialog as OriginalDialog} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-message-feedback/src/client/FeedbackDialog.tsx';
import {MessageFeedbackActions as OriginalActions} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-message-feedback/src/client/MessageFeedbackActions.tsx';
import {zh as commonZh} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/locale/src/locales/zh.ts';
import {FEEDBACK_CATEGORIES} from '../../../../dsh-rust-port-checks/original-841f76d/packages/feedback/command-feedback/src/index.ts';
import {en,zh} from '../../../app/src/client-modules/packages/client/ui-message-feedback/src/client/locales.js';
import FeedbackDialog from '../../../app/src/message-feedback/FeedbackDialog.svelte';
import MessageFeedbackActions from '../../../app/src/message-feedback/MessageFeedbackActions.svelte';

beforeEach(()=>{stubBrowserApis(vi);});
afterEach(()=>{document.body.replaceChildren();vi.useRealTimers();vi.unstubAllGlobals();});
const same=records=>sameRecords(expect,records);
const half=list=>list.slice(list.length/2);
/** makeTranslate(zh, commonZh) of the specs. */
const t=(key,params)=>{
  const template=zh[key] ?? commonZh[key] ?? key;
  return params ? template.replace(/\{(\w+)\}/g,(m,name)=>name in params?String(params[name]):m) : template;
};
const byLabel=label=>document.body.querySelector(`[aria-label="${label}"]`);
const textShown=text=>[...document.body.querySelectorAll('*')].some(node=>node.children.length===0 && node.textContent===text);

// ---- FeedbackDialog (feedback-dialog.client.spec.tsx) ----
const VERBS=['edit','submit','dismiss','dismissFailure','dismissToast'];
function dialogProps(overrides={}) {
  const state={target:{kind:'session'},category:null,text:'',submitting:false,failure:null,toast:0,...overrides};
  return (framework,log)=>({
    useDialog:fixed(state),t,
    // The FeedbackDialogInjected verbs take no argument but edit's draft and dismissToast's seq; what a primitive passes
    // beyond that (the Modal close button's click event) is not recorded.
    ...Object.fromEntries(VERBS.map(verb=>[verb,(...args)=>{log.push(verb==='edit'||verb==='dismissToast'?[verb,...args]:[verb]);return verb==='submit'?Promise.resolve():undefined;}])),
  });
}

it('FeedbackDialog owns the conversation-log disclosure and stability category in both supported locales',()=>{
  expect(zh['dialog.hint']).toBe('填写详情以帮助我们改进体验，提交内容会包括当前对话的日志');
  expect(en['dialog.hint']).toBe('Add details to help us improve. Your submission will include the current conversation log.');
  expect(zh['category.service-stability']).toBe('稳定性和速度');
  expect(en['category.service-stability']).toBe('Stability and speed');
});

it('FeedbackDialog renders nothing but the probe while closed with no toast',async()=>{
  const seen=[];
  same(await both(OriginalDialog,FeedbackDialog,dialogProps({target:null}),[
    ['query',run(()=>{seen.push(allByRole('dialog').length,allByRole('alert').length);})]]));
  expect(seen).toEqual([0,0,0,0]);
});

it('FeedbackDialog shows every category, the detail box with the hint, and an enabled Submit for an empty draft',async()=>{
  const seen=[];
  same(await both(OriginalDialog,FeedbackDialog,dialogProps(),[['query',run(()=>{
    seen.push(allByRole('dialog',zh['dialog.title']).length,
      [...byRole('group',zh['dialog.categories']).querySelectorAll('button')].map(chip=>chip.textContent),
      byLabel(zh['dialog.detail']).getAttribute('placeholder'),byRole('button',commonZh.submit).hasAttribute('disabled'));
  })]]));
  expect(half(seen)).toEqual([1,FEEDBACK_CATEGORIES.map(category=>zh[`category.${category}`]),zh['dialog.hint'],false]);
});

const chips=()=>[...byRole('group',zh['dialog.categories']).querySelectorAll('button')];
it('FeedbackDialog selects a chip, and clears it when the selected chip is clicked again',async()=>{
  const seen=[];
  const [,actual]=same(await both(OriginalDialog,FeedbackDialog,dialogProps({category:'task-result'}),[
    ['pressed',run(()=>{seen.push(chips()[0].getAttribute('aria-pressed'),chips()[1].getAttribute('aria-pressed'));})],
    ['other',clickOn(()=>chips()[1])],['same',clickOn(()=>chips()[0])],
  ]));
  expect(half(seen)).toEqual(['true','false']);
  expect(actual.at(-1).log).toEqual([['edit',{category:'instruction-following'}],['edit',{category:null}]]);
});

it('FeedbackDialog forwards typing, submits, and closes through the injected verbs',async()=>{
  const [,actual]=same(await both(OriginalDialog,FeedbackDialog,dialogProps({text:'draft'}),[
    ['type',async({dispatch})=>{dispatch(()=>{
      const area=byLabel(zh['dialog.detail']);
      Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype,'value').set.call(area,'draft more');
      area.dispatchEvent(new Event('input',{bubbles:true}));
    });}],
    ['submit',clickOn(()=>byRole('button',commonZh.submit))],
    ['close',clickOn(()=>byRole('button',commonZh.close))],
  ]));
  expect(actual.at(-1).log).toEqual([['edit',{text:'draft more'}],['submit'],['dismiss']]);
});

it('FeedbackDialog disables Submit and the chips while a submission is in flight',async()=>{
  const seen=[];
  same(await both(OriginalDialog,FeedbackDialog,dialogProps({submitting:true}),[['query',run(()=>{
    seen.push(byRole('button',commonZh.submitting).hasAttribute('disabled'),chips().every(chip=>chip.hasAttribute('disabled')));
  })]]));
  expect(seen).toEqual([true,true,true,true]);
});

it('FeedbackDialog renders submission failures as toasts outside the dialog',async()=>{
  for(const [failure,key] of [['version-conflict','error.conflict'],['note-too-large','error.noteTooLarge'],['session-not-found','error.generic']]) {
    const seen=[];
    same(await both(OriginalDialog,FeedbackDialog,dialogProps({failure}),[['query',run(()=>{
      const toast=byRole('alert');seen.push(toast.textContent,byRole('dialog').contains(toast));
    })]]));
    expect(seen).toEqual([zh[key],false,zh[key],false]);
  }
});

/** Mount one framework's component, returning its log and an unmount. */
async function mounted(framework,props) {
  const target=document.body.appendChild(document.createElement('div'));
  const log=[];
  if(framework==='react') {
    const {React,createRoot,act}=await loadReact();
    const root=createRoot(target);
    const component=props.component.react;
    act(()=>root.render(React.createElement(component,props.values(framework,log,React))));
    return {log,act:fn=>act(fn),unmount:()=>act(()=>root.unmount())};
  }
  const view=mountComponent(props.component.svelte,target,props.values(framework,log));
  return {log,act:fn=>flushSync(fn),unmount:()=>view.destroy()};
}
const DIALOG={react:OriginalDialog,svelte:FeedbackDialog};

it('FeedbackDialog retires a submission-failure toast after its extended hold',async()=>{
  for(const framework of ['react','svelte']) {
    vi.useFakeTimers();
    const ui=await mounted(framework,{component:DIALOG,values:dialogProps({failure:'version-conflict'})});
    ui.act(()=>{vi.advanceTimersByTime(7000);});
    expect(ui.log.filter(([verb])=>verb==='dismissFailure')).toHaveLength(1);
    await ui.unmount();vi.useRealTimers();document.body.replaceChildren();
  }
});

it('FeedbackDialog retires the toast when the entry unmounts, so a Session switch does not replay it',async()=>{
  for(const framework of ['react','svelte']) {
    const ui=await mounted(framework,{component:DIALOG,values:dialogProps({target:null,toast:3})});
    await ui.unmount();
    expect(ui.log).toContainEqual(['dismissToast',3]);
    document.body.replaceChildren();
  }
});

it('FeedbackDialog shows the acknowledgement toast and retires it after the fade',async()=>{
  same(await both(OriginalDialog,FeedbackDialog,dialogProps({target:null,toast:3})));
  for(const framework of ['react','svelte']) {
    vi.useFakeTimers();
    const ui=await mounted(framework,{component:DIALOG,values:dialogProps({target:null,toast:3})});
    expect(byRole('alert').textContent).toBe(zh['toast.recorded']);
    ui.act(()=>{vi.advanceTimersByTime(4000);});
    expect(ui.log).toContainEqual(['dismissToast',3]);
    await ui.unmount();vi.useRealTimers();document.body.replaceChildren();
  }
});

// ---- MessageFeedbackActions (message-feedback-actions.client.spec.tsx) ----
const MSG='m-1';
const item=(overrides={})=>({messageId:MSG,rating:'positive',version:'v1',createdAt:1,updatedAt:1,...overrides});
/** The spec's mount(): a fixed view and recording verbs; `gates` lets a case hold ensure/retract open. */
function actionProps(options={}) {
  return (framework,log)=>{
    const view={status:options.status ?? 'ready',items:new Map(options.current===undefined?[]:[[MSG,options.current]]),error:null};
    return {
      messageId:MSG,t,useFeedback:fixed(view),
      ensure:()=>{log.push(['ensure']);return options.ensure?.(framework) ?? Promise.resolve(options.ensureResult ?? {ok:true});},
      current:id=>{log.push(['current',id]);return options.committed ?? options.current;},
      retract:(id,rating)=>{log.push(['retract',id,rating]);return options.retract?.(framework) ?? Promise.resolve(options.retractResult ?? {ok:true});},
      openDialog:(id,rating)=>{log.push(['openDialog',id,rating]);},
      useAccess:action=>{log.push(['access',action]);return options.allowed ?? true;},
    };
  };
}
const verbs=log=>log.filter(([verb])=>verb!=='access' && verb!=='current');

it('MessageFeedbackActions renders nothing and reads nothing while the current Peer may not record message feedback in this Session',async()=>{
  const [expected,actual]=same(await both(OriginalActions,MessageFeedbackActions,actionProps({allowed:false})));
  expect(actual.at(-1)).toMatchObject({root:[],portals:[]});
  expect(actual.at(-1).log).toContainEqual(['access','messageFeedback/put']);
  expect(verbs(actual.at(-1).log)).toEqual([]);
  void expected;
});

it('MessageFeedbackActions renders both rating buttons unpressed with no recorded feedback',async()=>{
  const seen=[];
  same(await both(OriginalActions,MessageFeedbackActions,actionProps(),[['query',run(()=>{
    seen.push(byLabel(zh['action.like']).getAttribute('aria-pressed'),byLabel(zh['action.dislike']).getAttribute('aria-pressed'));})]]));
  expect(half(seen)).toEqual(['false','false']);
});

it('MessageFeedbackActions marks the recorded rating pressed, fills its glyph, and offers to retract it',async()=>{
  const seen=[];
  same(await both(OriginalActions,MessageFeedbackActions,actionProps({current:item({rating:'negative'})}),[['query',run(()=>{
    const dislike=byLabel(zh['action.dislikeActive']),like=byLabel(zh['action.like']);
    seen.push(dislike.getAttribute('aria-pressed'),dislike.hasAttribute('data-active'),like.getAttribute('aria-pressed'),like.hasAttribute('data-active'));
  })]]));
  expect(half(seen)).toEqual(['true',true,'false',false]);
});

it('MessageFeedbackActions reads the Session feedback on first interaction, once',async()=>{
  const [,actual]=same(await both(OriginalActions,MessageFeedbackActions,actionProps(),[
    ['enter',pointer(()=>byLabel(zh['action.like']),'pointerenter')],
    ['enter again',pointer(()=>byLabel(zh['action.like']),'pointerenter')],
    ['focus',run(()=>{byLabel(zh['action.dislike']).focus();})],
  ]));
  expect(verbs(actual.at(-1).log)).toEqual([['ensure']]);
});

it('MessageFeedbackActions does not read the Session feedback on mount',async()=>{
  const [,actual]=same(await both(OriginalActions,MessageFeedbackActions,actionProps()));
  expect(verbs(actual.at(-1).log)).toEqual([]);
});

for(const [name,options,label,expected] of [
  ['opens the dialog for a Like instead of recording it',{},'action.like',[['ensure'],['openDialog',MSG,'positive']]],
  ['opens the dialog for a Like that replaces a recorded Dislike',{current:item({rating:'negative'})},'action.like',[['ensure'],['openDialog',MSG,'positive']]],
  ['retracts a recorded Like on click without the dialog',{current:item({rating:'positive'})},'action.likeActive',[['ensure'],['retract',MSG,'positive']]],
  ['opens the dialog for a Dislike instead of recording it',{},'action.dislike',[['ensure'],['openDialog',MSG,'negative']]],
  ['opens the dialog for a Dislike that replaces a recorded Like',{current:item({rating:'positive'})},'action.dislike',[['ensure'],['openDialog',MSG,'negative']]],
  ['opens the dialog for a Dislike when the seeding read fails, leaving the put to decide',{ensureResult:{ok:false,error:{code:'session-not-found',message:'gone'}}},'action.dislike',[['ensure'],['openDialog',MSG,'negative']]],
  ['decides a Dislike from the committed item, so a cold row retracts a stored Dislike',{committed:item({rating:'negative'})},'action.dislike',[['ensure'],['retract',MSG,'negative']]],
  ['retracts a recorded Dislike on click without the dialog',{current:item({rating:'negative'})},'action.dislikeActive',[['ensure'],['retract',MSG,'negative']]],
]) it('MessageFeedbackActions '+name,async()=>{
  const seen=[];
  const [,actual]=same(await both(OriginalActions,MessageFeedbackActions,actionProps(options),[
    ['click',clickOn(()=>byLabel(zh[label]))],['settled',settle()],
    ['enabled',run(()=>{seen.push(byLabel(zh[label]).hasAttribute('disabled'));})],
  ]));
  expect(verbs(actual.at(-1).log)).toEqual(expected);
  expect(seen).toEqual([false,false]);
});

for(const [name,options,label,copy] of [
  ['reports a lost retraction race with the conflict copy',{current:item({rating:'positive'}),retractResult:{ok:false,error:{code:'version-conflict',message:'feedback changed elsewhere'}}},'action.likeActive','error.conflict'],
  ['reports any other retraction failure with the generic copy',{current:item({rating:'positive'}),retractResult:{ok:false,error:{code:'target-not-found',message:'no such message'}}},'action.likeActive','error.generic'],
  ['reports a failed retraction of a recorded Dislike',{current:item({rating:'negative'}),retractResult:{ok:false,error:{code:'version-conflict',message:'feedback changed elsewhere'}}},'action.dislikeActive','error.conflict'],
  ['prefers the action failure over the load notice',{status:'error',current:item({rating:'positive'}),retractResult:{ok:false,error:{code:'target-not-found',message:'gone'}}},'action.likeActive','error.generic'],
]) it('MessageFeedbackActions '+name,async()=>{
  const seen=[];
  same(await both(OriginalActions,MessageFeedbackActions,actionProps(options),[
    ['click',clickOn(()=>byLabel(zh[label]))],['settled',settle()],
    ['copy',run(()=>{seen.push(textShown(zh[copy]),textShown(zh['error.load']));})],
  ]));
  expect(seen).toEqual([true,false,true,false]);
});

it('MessageFeedbackActions surfaces a failed list load next to the controls',async()=>{
  const seen=[];
  same(await both(OriginalActions,MessageFeedbackActions,actionProps({status:'error'}),[['query',run(()=>{seen.push(textShown(zh['error.load']));})]]));
  expect(seen).toEqual([true,true]);
});

const ACTIONS={react:OriginalActions,svelte:MessageFeedbackActions};
for(const [name,options,label,waitRetract] of [
  ['publishes no state after the row unmounts mid-flight',{current:item({rating:'positive'}),gate:'retract',result:{ok:false,error:{code:'target-not-found',message:'gone'}}},'action.likeActive',false],
  ['publishes no state after the row unmounts before the seeding read settles',{status:'cold',gate:'ensure',result:{ok:true}},'action.dislike',false],
  ['publishes no state after the row unmounts mid-retraction',{current:item({rating:'negative'}),gate:'retract',result:{ok:false,error:{code:'target-not-found',message:'gone'}}},'action.dislikeActive',true],
]) it('MessageFeedbackActions '+name,async()=>{
  for(const framework of ['react','svelte']) {
    const gate=deferred();
    const ui=await mounted(framework,{component:ACTIONS,values:actionProps({...options,[options.gate]:()=>gate.promise})});
    const errors=[];
    const onError=event=>{errors.push(event.error);};
    window.addEventListener('error',onError);
    ui.act(()=>{byLabel(zh[label]).click();});
    if(waitRetract) await vi.waitFor(()=>{expect(ui.log).toContainEqual(['retract',MSG,'negative']);});
    await ui.unmount();
    gate.resolve(options.result);
    await gate.promise;
    await new Promise(r=>setTimeout(r));
    window.removeEventListener('error',onError);
    expect(errors).toEqual([]);
    expect(ui.log.filter(([verb])=>verb==='openDialog')).toEqual([]);
    document.body.replaceChildren();
  }
});
