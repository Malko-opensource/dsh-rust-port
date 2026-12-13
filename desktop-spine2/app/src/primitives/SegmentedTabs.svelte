<script module lang="ts">
type ControlContent = import('svelte').Snippet | string | number | bigint | boolean | null | undefined | readonly ControlContent[];
export interface SegmentedTab<Value extends string = string> {
  value: Value
  label: ControlContent
  id: string
  panelId: string
}
</script>
<script lang="ts">
import clsx from 'clsx';
import Pill from "./Pill.svelte";
import css from "../ported/packages/client/ui-primitives/src/client/SegmentedTabs.module.css";
let { items, value, onChange, label, className, size = 'md' } = $props();
const selectedIndex = $derived(items.findIndex(item => item.value === value));
const onKeyDown = (event, index) => {
        let next;
        switch (event.key) {
            case 'ArrowLeft':
                next = (index + items.length - 1) % items.length;
                break;
            case 'ArrowRight':
                next = (index + 1) % items.length;
                break;
            case 'Home':
                next = 0;
                break;
            case 'End':
                next = items.length - 1;
                break;
            default: return;
        }
        event.preventDefault();
        event.stopPropagation();
        const tablist = event.currentTarget.parentElement;
        const nextItem = items[next];
        if (tablist === null || nextItem === undefined)
            return;
        tablist.querySelectorAll('[role="tab"]').item(next).focus();
        onChange(nextItem.value);
    };
</script>
{#snippet controlContent(node)}{#if typeof node === "function"}{@render node()}{:else if Array.isArray(node)}{#each node as part}{@render controlContent(part)}{/each}{:else if typeof node === "string" || typeof node === "number" || typeof node === "bigint"}{node}{/if}{/snippet}
<div role="tablist" data-size={size} aria-label={label} class={clsx(css.tabs, className)} style:grid-template-columns={`repeat(${items.length}, minmax(0, 1fr))`}><span class={css.indicator} aria-hidden="true" style:width={`calc((100% - 2 * var(--segmented-tabs-inset)) / ${items.length})`} style:transform={`translateX(${selectedIndex * 100}%)`}></span>{#each items as item, index (item.value)}<Pill id={item.id} role="tab" className={css.tab} aria-selected={value === item.value} aria-controls={item.panelId} tabIndex={value === item.value ? 0 : -1} onClick={() => { onChange(item.value); }} onKeyDown={(event) => { onKeyDown(event, index); }}>{@render controlContent(item.label)}</Pill>{/each}</div>
