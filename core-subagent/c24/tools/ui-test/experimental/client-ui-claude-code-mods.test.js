// Parity: original client-ui-claude-code-mods Band (React) vs the Svelte port in
// app/src/experimental/client-ui-claude-code-mods. Replays the original band.client.spec.tsx: drawing nothing without a
// tree, Text/Box attributes and style, buttons with hotkeys, a press with the generation, the busy state and failure.
import {afterEach,expect,it} from 'vitest';
import {both,click,observe,store,translator} from './experimental-ui-kit.js';
import {settle} from './client-ui-voice-input-helpers.js';
import {Band as OriginalBand} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-claude-code-mods/src/client/Band.tsx';
import {zh} from '../../../app/src/ported/packages/experimental/client-ui-claude-code-mods/src/client/locales.ts';
import Band from '../../../app/src/experimental/client-ui-claude-code-mods/Band.svelte';

const t=translator(zh);
afterEach(()=>{document.body.replaceChildren();});
// Exact comparison: no whitespace, id or value normalization beyond the kit's own snapshot rules.
const same=([expected,actual])=>expect(actual).toEqual(expected);

const WEATHER={generation:3,tree:[{type:'Box',props:{flexDirection:'row',paddingX:1,gap:1},children:[
  {type:'Text',props:{color:'yellow',bold:true},children:['☀  Clear']},
  {type:'Text',props:{},children:['  18% of context']},
  {type:'Text',props:{dimColor:true,italic:true,underline:true},children:['  36k / 200k']},
  'plain tail']}]};
const HOLD={generation:4,tree:[{type:'Box',props:{flexDirection:'column',border:true,borderColor:'yellow',padding:1},children:[
  {type:'Text',props:{color:'nonsense'},children:['Blast Radius: rm -rf build']},
  {type:'Text',props:{color:'grey'},children:['grey text']},
  {type:'Box',props:{flexDirection:'row'},children:[
    {type:'Button',props:{label:'Proceed',hotkey:'1'},children:[],actionId:'a0'},
    {type:'Button',props:{label:'Cancel',hotkey:'2'},children:[],actionId:'a1'},
    {type:'Button',props:{label:'Inert'},children:[]},
    {type:'Button',props:{label:'Off',disabled:true},children:[],actionId:'a2'}]}]},'top-level text',
  {type:'Box',props:{border:false,paddingY:2},children:[]}]};

it('Band draws nothing without a tree, then the tree as the Host serialized it',async()=>{
  let state;
  const props=(framework,log,React)=>(state=store(undefined),{t,press:async(...a)=>{log.push(['press',...a]);},useBand:observe(state,framework,React)});
  same(await both(OriginalBand,Band,props,[
    ['null tree',async({dispatch})=>dispatch(()=>state.set({generation:1,tree:null}))],
    ['weather',async({dispatch})=>dispatch(()=>state.set(WEATHER))],
    ['hold',async({dispatch})=>dispatch(()=>state.set(HOLD))],
    ['gone',async({dispatch})=>dispatch(()=>state.set(undefined))],
  ]));
});

it('Band presses with the generation it saw, is busy while pending, and reports a failure',async()=>{
  let state,outcomes;
  const props=(framework,log,React)=>{
    state=store(HOLD);outcomes=[];
    return {t,useBand:observe(state,framework,React),press:(generation,actionId)=>{log.push(['press',generation,actionId]);
      return new Promise((resolve,reject)=>outcomes.push({resolve,reject}));}};
  };
  const button=label=>async api=>{api.dispatch(()=>[...api.queryAll('button')].find(b=>b.firstChild.textContent===label).click());};
  const result=await both(OriginalBand,Band,props,[
    ['press proceed',button('Proceed')],
    ['resolve',async()=>{outcomes[0].resolve();}],['resolved',settle()],
    ['press cancel',button('Cancel')],
    ['reject',async()=>{outcomes[1].reject(new Error('host refused'));}],['rejected',settle()],
    ['press inert',button('Inert')],['press off',button('Off')],
    ['new generation',async({dispatch})=>dispatch(()=>state.set({...HOLD,generation:5}))],
    ['press again',button('Proceed')],
    ['reject string',async()=>{outcomes[2].reject('offline');}],['rejected2',settle()],
  ]);
  same(result);
  expect(result[0].at(-1).log).toEqual([['press',4,'a0'],['press',4,'a1'],['press',5,'a0']]);
});
