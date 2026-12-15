<script>
  import {getContext, untrack} from 'svelte';
  import {markdownDelegate} from './delegate.js';
  import Nodes from './Nodes.svelte';
  import {renderSubscriptions} from '../external-snapshot.svelte.js';
  let {factory,props,namespace,instanceId}=$props();
  const empty=Object.freeze({});
  const read=untrack(()=>factory.initialize(props,getContext(markdownDelegate) ?? (()=>empty),instanceId));
  const readFrame=untrack(()=>factory.subscriptions?renderSubscriptions(frame=>read(props,frame)):()=>read(props));
  const content=$derived(readFrame());
</script>

<Nodes node={content} {namespace}/>

