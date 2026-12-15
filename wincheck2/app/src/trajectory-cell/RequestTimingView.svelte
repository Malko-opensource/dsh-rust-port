<script>
  import Nodes from '../markdown/Nodes.svelte';
  import {RequestTiming,requestTimingSelection} from '../markdown/generated/RequestTiming.js';
  import {deriveTrajectoryLayout,appendTrajectoryPartialLayout} from '../client-modules/packages/client/ui-trajectory/src/client/layout.js';
  import {flattenRecords} from '../transcript-feedback/trajectory-folds.js';
  import {lastCellIndex} from '../transcript-feedback/trajectory-resident-page.js';

  let {snapshot,request,t,preview=false}=$props();
  const records=$derived.by(()=>{
    if(!snapshot||!request)return [];
    const partial=snapshot.partial??null;
    const finalized=deriveTrajectoryLayout({nodes:snapshot.eventNodes,eventLocations:snapshot.eventLocations,
      partial:partial===null?null:{turn:partial.turn,step:partial.step,blocks:[]},
      requests:snapshot.requests,runningCalls:snapshot.runningCalls??[],systemPrompts:snapshot.systemPrompts,callSchemas:snapshot.callSchemas},t);
    return flattenRecords(appendTrajectoryPartialLayout(finalized,partial,lastCellIndex(finalized),t));
  });
  const selection=$derived(requestTimingSelection(records,request));
  const node=$derived(RequestTiming({...selection,request,preview,t}));
</script>

<Nodes {node}/>
