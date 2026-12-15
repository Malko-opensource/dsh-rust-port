<script>
  import {setContext,untrack} from 'svelte';
  import FactoryLocal from './FactoryLocal.svelte';
  import {slotEnvironment} from './slot-elements.js';
  import {factoryAncestors,factoryOccurrence} from './factory-scope.js';
  import {chooseFactoryLocal,factoryProps,occurrenceBinding} from './factory-outlet.js';
  import {factoryKit,runInject} from './slot-bindings.js';
  import {snapshot} from './sidebar-snapshot.js';
  let {host,definition,inputProps,binding,selected,caller,ancestors}=$props();
  const occurrence={};
  const rootBinding=$derived(snapshot(host.root));
  const scopeBinding=$derived(occurrenceBinding(definition,binding));
  const kit=$derived.by(()=>{
    snapshot(host.locale);
    return factoryKit(host,definition,rootBinding,scopeBinding,occurrence);
  });
  const actions=$derived(kit.actions);
  const injected=$derived.by(()=>{
    const entry=definition,scope=scopeBinding,storeActions=actions;
    return untrack(()=>runInject(entry,scope,storeActions));
  });
  const registrationKit=$derived({...kit.registrationKit,...injected});
  const context={get host(){return host;},get definition(){return definition;},get selected(){return selected;},
    get registrationKit(){return registrationKit;},get rootBinding(){return rootBinding;},get caller(){return caller;}};
  setContext(factoryOccurrence,context);
  setContext(factoryAncestors,{get value(){return ancestors;}});
  setContext(slotEnvironment,{get host(){return host;},get binding(){return binding;}});
  $effect(()=>host.retainFactoryOccurrence(definition,occurrence));
  const locals=new Map();
  function useFactorySlot(name,fallback) {
    const choice=chooseFactoryLocal(context,name,fallback);
    let byComponent=locals.get(name);
    if(!byComponent)locals.set(name,byComponent=new WeakMap());
    let byOrigin=byComponent.get(choice.Selected);
    if(!byOrigin)byComponent.set(choice.Selected,byOrigin=new Map());
    let component=byOrigin.get(choice.usesFallback);
    if(!component){
      component=(anchor,localProps)=>FactoryLocal(anchor,{choice,localProps});
      byOrigin.set(choice.usesFallback,component);
    }
    return component;
  }
  const props=$derived(factoryProps(definition,kit.kit,injected,inputProps,useFactorySlot));
</script>
<definition.component {...props}/>
