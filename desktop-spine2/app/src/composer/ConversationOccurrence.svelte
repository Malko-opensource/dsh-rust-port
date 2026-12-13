<!-- One `conversation.content` occurrence over an explicit Session binding: FactoryOccurrence.svelte with the
     desktop-safe kit (conversation-kit.js). -->
<script>
  import {setContext, untrack} from 'svelte';
  import FactoryLocal from '../FactoryLocal.svelte';
  import {slotEnvironment} from '../slot-elements.js';
  import {factoryAncestors, factoryOccurrence} from '../factory-scope.js';
  import {chooseFactoryLocal, factoryProps, EMPTY_FACTORY_SELECTION} from '../factory-outlet.js';
  import {runInject} from '../slot-bindings.js';
  import {snapshot} from '../sidebar-snapshot.js';
  import {conversationKit} from './conversation-kit.js';
  let {host, definition: liveDefinition, binding, inputProps} = $props();
  // The occurrence's definition is fixed for its lifetime: its host re-keys it per Factory version, and a withdrawn
  // Factory's occurrence keeps its own definition while it leaves.
  const definition = untrack(() => liveDefinition);
  const occurrence = {};
  const selected = EMPTY_FACTORY_SELECTION;
  const rootBinding = $derived(snapshot(host.root));
  const kit = $derived.by(() => {
    snapshot(host.locale);
    return conversationKit(host, definition, rootBinding, binding, occurrence);
  });
  const actions = $derived(kit.actions);
  const injected = $derived.by(() => {
    const entry = definition, scope = binding, storeActions = actions;
    return untrack(() => runInject(entry, scope, storeActions));
  });
  const registrationKit = $derived({...kit.registrationKit, ...injected});
  const context = {get host() { return host; }, get definition() { return definition; }, get selected() { return selected; },
    get registrationKit() { return registrationKit; }, get rootBinding() { return rootBinding; }, get caller() { return definition; }};
  setContext(factoryOccurrence, context);
  setContext(factoryAncestors, {get value() { return new Set([definition.name]); }});
  setContext(slotEnvironment, {get host() { return host; }, get binding() { return binding; }});
  $effect(() => host.retainFactoryOccurrence(definition, occurrence));
  const locals = new Map();
  const occurrenceHost = new Proxy(untrack(() => host), {get:(target, key) => key === 'isFactoryLive'
    ? candidate => candidate === definition || target.isFactoryLive(candidate)
    : Reflect.get(target, key)});
  function useFactorySlot(name, fallback) {
    const choice = chooseFactoryLocal(context, name, fallback);
    let component = locals.get(name)?.get(choice.Selected);
    if (!component) {
      // The local slot's content may re-render while a withdrawn Factory's occurrence is leaving (its ConversationHost
      // flips on the next flush, and the content's teardown can re-read the slot); this occurrence's own definition
      // reads live for its local slots, so that last render is not a stale-authorization crash.
      const local = {...choice, host:occurrenceHost};
      component = (anchor, localProps) => FactoryLocal(anchor, {choice:local, localProps});
      if (!locals.has(name)) locals.set(name, new WeakMap());
      locals.get(name).set(choice.Selected, component);
    }
    return component;
  }
  const props = $derived(factoryProps(definition, kit.kit, injected, inputProps, useFactorySlot));
</script>
<definition.component {...props} />
