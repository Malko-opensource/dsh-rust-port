import {snapshot} from './sidebar-snapshot.js';
import ScopeArea from './ScopeArea.svelte';
import {SlotAssemblyError} from './ported/packages/client/ui-renderer/src/client/errors.ts';

export const factoryOccurrence=Symbol('factory occurrence');
export const factoryAncestors=Symbol('factory ancestors');
const providers=new WeakMap();
export function scopeAreaProvider(adapter) {
  let provider=providers.get(adapter);
  if(provider) return provider;
  if(!adapter.renderArea)throw new SlotAssemblyError("scope 'session' adapter does not provide its area renderer");
  provider=(anchor,props)=>ScopeArea(anchor,{adapter,areaProps:props});
  providers.set(adapter,provider);
  return provider;
}

export function currentFactoryBinding(host, inherited) {
  if (inherited !== undefined) return inherited;
  snapshot(host.scopeRevision);
  const adapter = host.scope('session-maybe');
  if (adapter === undefined) throw new SlotAssemblyError("scope 'session-maybe' rendered without an installed adapter");
  return snapshot(adapter.current);
}
