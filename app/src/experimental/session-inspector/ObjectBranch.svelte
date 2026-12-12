<script>
// Port of ObjectBranch (views/InspectorObjectTree.tsx): one lazily expanded field of the Inspector value tree.
// Reference links, cycles, accessors and absent slots render as leaves; collections page in steps of 50.
import { InspectorObjectValue } from '../../ported/packages/experimental/session-inspector/src/client/views/object-value.ts';
import css from '../../ported/packages/experimental/session-inspector/src/client/views/inspector.module.css';
import ObjectBranch from './ObjectBranch.svelte';
let { value, name, path, ancestors, root, accessor, absent, navigation, t } = $props();
const PAGE_SIZE = 50;
const json = $derived(navigation === undefined);
// svelte-ignore state_referenced_locally
let expanded = $state(root === true || navigation === undefined);
// svelte-ignore state_referenced_locally
let limit = $state(navigation === undefined ? Infinity : PAGE_SIZE);
const content = $derived.by(() => {
  const objects = navigation?.objects;
  void navigation?.revision;
  try {
    const reference = !root && value !== null && typeof value === 'object' ? objects?.reference(value) : undefined;
    const circular = value !== null && typeof value === 'object' ? ancestors.get(value) : undefined;
    const inline = reference === undefined || reference.kind === 'nodeData';
    const display = inline && circular === undefined && !accessor ? new InspectorObjectValue(value) : undefined;
    const entries = [];
    if (expanded && display?.expandable === true) {
      for (const entry of display.entries()) {
        if (json && entry.properties) continue;
        entries.push(entry);
        if (entries.length > limit) break;
      }
    }
    return { reference, circular, display, entries, error: undefined };
  } catch (error) {
    return { error: error instanceof Error ? error.message : String(error) };
  }
});
const children = $derived.by(() => {
  const next = new Map(ancestors);
  if (value !== null && typeof value === 'object') next.set(value, path);
  return next;
});
const reference = $derived(content.reference);
const display = $derived(content.display);
</script>
{#snippet field()}<span class={css.objectField}>{name}{": "}</span>{/snippet}
{#snippet link()}{#if reference !== undefined && navigation !== undefined}<button type="button" class={css.objectReference}
    onclick={(event) => { event.preventDefault(); event.stopPropagation(); navigation.navigate(reference); }}>↗ {t(`object.${reference.kind}`)} · {reference.identity}</button>{/if}{/snippet}
{#if content.error !== undefined}<li role="alert">{@render field()}{content.error}</li>
{:else if absent}<li>{@render field()}<span class={css.objectMuted}>{t('object.absent')}</span></li>
{:else if accessor}<li>{@render field()}<span class={css.objectMuted}>{t('object.accessor')}</span></li>
{:else if reference !== undefined && (reference.kind !== 'nodeData' || content.circular !== undefined)}<li>{@render field()}{@render link()}</li>
{:else if content.circular !== undefined}<li>{@render field()}<span class={css.objectMuted}>↩ {content.circular}</span></li>
{:else if !display.expandable}<li>{@render field()}<span class={css.objectValue}>{display.label}</span></li>
{:else}<li><details open={expanded} ontoggle={(event) => { expanded = event.currentTarget.open; }}><summary>{@render field()}{@render link()} <span class={css.objectMuted}>{display.label}</span></summary>{#if expanded}<ul>{#each content.entries.slice(0, limit) as entry (entry.key)}<ObjectBranch value={entry.value} accessor={entry.accessor} absent={entry.absent}
        name={entry.properties ? t('object.properties') : entry.name}
        path={entry.properties ? path : `${path}.${entry.name}`} ancestors={children} {navigation} {t} />{/each}{#if content.entries.length === 0}<li class={css.objectMuted}>{t('object.empty')}</li>{/if}{#if content.entries.length > limit}<li><button type="button" class={css.objectReference}
        onclick={() => { limit = limit + PAGE_SIZE; }}>{t('object.more')}</button></li>{/if}</ul>{/if}</details></li>{/if}
