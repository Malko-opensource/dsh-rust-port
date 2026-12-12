<!-- Port of RuleZoneRow from packages/client/ui-schedule/src/client/RuleSelectRow.tsx: the task detail's searchable,
     localized zone menu with recent choices. -->
<script>
  import { untrack } from 'svelte';
  import { TextSearchIndex } from '../../TextSearchIndex.ts';
  import { zoneChoices, zoneName } from './schedule-format.js';
  import { loadRecentTimeZones, rememberTimeZone } from '../../ported/packages/client/ui-schedule/src/client/recent-time-zones.ts';
  import RuleSelectRow from './RuleSelectRow.svelte';
  import { resampleSystemTimeZone, systemTimeZone } from './system-zone.svelte.js';
  import { controlled, valueAttribute } from './controlled.js';
  import css from '../../ported/packages/client/ui-schedule/src/client/TaskManagerPage.module.css';
  let { value, disabled, onChange, t } = $props();
  resampleSystemTimeZone();
  const systemZone = $derived(systemTimeZone());
  let query = $state('');
  let recent = $state.raw(untrack(() => loadRecentTimeZones(systemZone)));
  const id = $props.id();
  const catalog = $derived.by(() => {
    const byLabel = new Map();
    const at = Date.now();
    for (const zone of zoneChoices(value, systemZone, at)) {
      const label = zoneName(zone, systemZone, t, at);
      const existing = byLabel.get(label);
      if (existing === undefined) byLabel.set(label, { id: zone, label, zones: [zone] });
      else { existing.zones.push(zone); if (zone === value) existing.id = zone; }
    }
    return [...byLabel.values()];
  });
  // A row groups zones that share one label. The zone saved is the one the query names, by the same matching that kept
  // the row; the row's own id wins only while the query names it or names no zone at all. The label answers query terms
  // that name no zone, such as a localized city name.
  const rowIndex = $derived(new TextSearchIndex(
    catalog.map(item => ({ item, zones: new TextSearchIndex(item.zones, zone => ({ fuzzy: [zone, item.label] })) })),
    ({ item }) => ({ fuzzy: [...item.zones, item.label] }),
  ));
  const items = $derived.by(() => {
    const searching = query.trim() !== '';
    const matches = rowIndex.search(query).map(({ item, zones }) => {
      if (!searching) return item;
      const named = zones.search(query);
      return { ...item, id: named.includes(item.id) ? item.id : named[0] ?? item.id };
    });
    const recentItems = !searching ? recent.flatMap((zone) => {
      const item = catalog.find(item => item.zones.includes(zone));
      return item === undefined ? [] : [{ ...item, id: zone }];
    }).filter((item, index, items) => items.findIndex(candidate => candidate.label === item.label) === index) : [];
    const available = matches.filter(item => !recentItems.some(recent => recent.label === item.label));
    return recentItems.length === 0 ? available : available.length === 0 ? recentItems
      : [...recentItems, { type: 'separator', id: `${id}-recent` }, ...available];
  });
</script>
{#snippet header()}<input class={css.zoneSearch} type="search" value={query} data-menu-field="" placeholder={t('timing.zoneSearch')} aria-label={t('timing.zoneSearch')} {@attach controlled(() => query, (event) => { query = event.target.value; })} {@attach valueAttribute(() => query)} />{/snippet}
<RuleSelectRow label={t('timing.zone')} {value} current={zoneName(value, systemZone, t)} {disabled} onDismiss={() => { query = ''; }} items={items.length === 0 ? [{ id: `${id}-empty`, label: t('timing.zoneNoResults'), disabled: true }] : items} listClassName={css.zoneMenu} {header} onChange={(zone) => { query = ''; recent = rememberTimeZone(recent, zone); onChange(zone); }} />
