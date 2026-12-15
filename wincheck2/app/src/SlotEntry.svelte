<script>
  import {setContext} from 'svelte';
  import {entryBindings,contextualBindings} from './slot-bindings.js';
  import {slotEnvironment} from './slot-elements.js';

  let {host,slotKey,binding,entry,owner,hookContext,hasHookContext = false,children} = $props();
  setContext(slotEnvironment,{get host(){return host;},get binding(){return binding;}});
  const bound = $derived(entryBindings(host,entry,host.specOf(slotKey),binding));
  const contextual = $derived(contextualBindings(slotKey,bound,hookContext,hasHookContext));
</script>
<entry.component {...bound.props} {...contextual} {...owner} {...(children ? {children} : {})} />
