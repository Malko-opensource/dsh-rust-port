<script module>
// Selection helpers of ShareCapabilitiesPicker.tsx, carried by the generator as plain JS.
export { pluginDisplayName, pluginExposure, policyEndpoints, endpointSelected, setPluginExposure, setEndpointSelected,
  selectionForOffered, selectionKeys, sameKeys } from '../../projected-ui/packages/experimental/liveshare/src/client/ShareCapabilitiesPicker/values.js';
</script>
<script>
// Port of ShareCapabilitiesPicker (ShareCapabilitiesPicker.tsx): the global plugin switch and, for the custom
// switch, one row per installed plugin with method checkboxes for a partial selection.
import Checkbox from '../../primitives/Checkbox.svelte';
import { SegmentedControl } from './primitives.js';
import { endpointSelected, pluginDisplayName, pluginExposure, setEndpointSelected, setPluginExposure }
  from '../../projected-ui/packages/experimental/liveshare/src/client/ShareCapabilitiesPicker/values.js';
import css from '../../ported/packages/experimental/liveshare/src/client/ShareDialog.module.css';
let { offered, access, selection, disabled, controlId, onAccessChange, onChange, t } = $props();

function activeLanguage() {
  return (document.documentElement.lang || 'en').split('-')[0]?.toLowerCase() ?? 'en';
}
const groups = $derived(offered.filter(group => group.endpoints.length > 0));
const globalOptions = $derived([
  { value: 'none', label: t('dialog.capabilities.global.none') },
  { value: 'custom', label: t('dialog.capabilities.global.custom') },
  { value: 'all', label: t('dialog.capabilities.global.all') },
]);
const options = $derived([
  { value: 'none', label: t('dialog.capabilities.tier.none') },
  { value: 'all', label: t('dialog.capabilities.tier.all') },
  { value: 'partial', label: t('dialog.capabilities.partial') },
]);
const pickAccess = (next) => {
  if (next !== 'custom') onChange([]);
  onAccessChange(next);
};
const pickPlugin = (plugin, next) => {
  const policies = setPluginExposure(offered, selection, plugin, next);
  onAccessChange(policies.length === 0 ? 'none' : 'custom');
  onChange(policies);
};
</script>
{#if groups.length > 0}<div class={css.row}><span class={css.rowLabel}>{t('dialog.capabilities.global')}</span><SegmentedControl id={controlId + '-global'} label={t('dialog.capabilities.global')} value={access} {disabled} options={globalOptions} onChange={pickAccess} /></div>{#if access === 'custom'}<div class={css.capabilityList}>{#each groups as group, index (group.plugin)}{@const exposure = pluginExposure(selection, group.plugin)}{@const name = pluginDisplayName(group, activeLanguage())}<div class={css.capabilityPlugin}><div class={css.row}><span class={css.rowLabel} title={group.plugin}>{name}</span><SegmentedControl id={`${controlId}-plugin-${String(index)}`} label={name} value={exposure} {disabled} {options} onChange={(next) => { pickPlugin(group.plugin, next); }} /></div>{#if exposure === 'partial'}<div class={css.methodList}>{#each group.endpoints as endpoint (endpoint)}{@const description = group.descriptions?.[endpoint]}<div class={css.methodItem}><Checkbox label={endpoint.slice(endpoint.lastIndexOf('/') + 1)} checked={endpointSelected(offered, selection, group.plugin, endpoint)} {disabled} onChange={(checked) => { onChange(setEndpointSelected(offered, selection, group.plugin, endpoint, checked)); }} /><p class={css.methodDescription} title={description}>{description}</p></div>{/each}</div>{/if}</div>{/each}</div>{/if}{/if}
