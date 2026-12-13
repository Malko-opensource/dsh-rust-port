// Parity: the composer's context-occupancy meter. ORIGINAL React ContextMeter (packages/client/ui-conversation/src/
// client/skeleton/ContextMeter.tsx @ 841f76d) against the product's ContextMeter.svelte, with the same projection
// sources, the conversation dictionary and an inline portal on both sides; normalized DOM after each step.
import {afterEach,expect,it} from 'vitest';
import {both,observe,store,translator} from './experimental-ui-kit.js';
import {ContextMeter as Original} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-conversation/src/client/skeleton/ContextMeter.tsx';
import ContextMeter from '../../../app/src/composer/ContextMeter.svelte';
import InlinePortal from './ui2-core-portal-probe.svelte';
import {en} from '../../../app/src/ported/packages/client/ui-conversation/src/client/locales.ts';
import {en as common} from '../../../app/src/ported/packages/client/locale/src/locales/en.ts';

afterEach(()=>{document.body.replaceChildren();});
const t=translator({...common,...en});
function scenario(projections) {
  const sources=Object.fromEntries(Object.entries(projections).map(([key,value])=>[key,store(value)]));
  const useProjectionOf=(framework,React)=>{
    const hooks=Object.fromEntries(Object.entries(sources).map(([key,source])=>[key,observe(source,framework,React)]));
    return (key,select=v=>v)=>hooks[key] ? hooks[key](select) : select(undefined);
  };
  return {sources,props:(framework,log,React)=>({useProjection:useProjectionOf(framework,React),t,
    Portal:framework==='react'?({children})=>children:InlinePortal})};
}
async function compare(projections,steps=[]) {
  const s=scenario(projections);
  const [expected,actual]=await both(Original,ContextMeter,s.props,steps);
  // The anchor name carries each framework's generated id (React useId, Svelte $props.id).
  const view=records=>JSON.parse(JSON.stringify(records.map(({step,root,portals})=>({step,root,portals})))
    .replace(/--dsh-context-[\w-]+/g,'--dsh-context-<id>'));
  expect(view(actual)).toEqual(view(expected));
  return expected;
}
const open=['open',async({dispatch,query})=>dispatch(()=>query('button[aria-haspopup="dialog"]').click())];

it('renders nothing until both pressure and capacity are known',async()=>{
  const [render]=await compare({contextPressure:undefined,contextBreakdown:undefined});
  expect(render.root).toEqual([]);
  await compare({contextPressure:{pressureTokens:1200},contextBreakdown:undefined});
});

it('shows the ring and percentage, and opens the breakdown panel with its rows and bar segments',async()=>{
  const records=await compare({contextPressure:{pressureTokens:45_000,projectedTokens:46_500,contextWindow:128_000},
    contextBreakdown:{systemTokens:6_000,toolsTokens:14_000,messageTokens:26_500}},[open]);
  expect(JSON.stringify(records[1].root)).toContain('36%');
});

it('without a breakdown the panel has one segment and no rows; millions use the compact form',async()=>{
  await compare({contextPressure:{pressureTokens:1_500_000,contextWindow:2_000_000},contextBreakdown:undefined},[open]);
});
