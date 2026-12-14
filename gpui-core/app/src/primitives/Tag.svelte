<script module lang="ts">
export type TagTone =
  /** Hairline outline on tertiary text: the read-only default. */
  | 'outline'
  /** Inverted fill: one tag per group that names the current selection. */
  | 'solid'
  /** Platform-gray fill: a neutral fact with no status meaning. */
  | 'neutral'
  /** Text only, no fill: a fact stated more quietly than `neutral`. */
  | 'quiet'
  /** Tinted green: a healthy or enabled state. */
  | 'success'
  /** Tinted blue: informational classification, not health. */
  | 'info'
  /** Tinted amber: attention needed, not yet a failure. */
  | 'warning'
  /** Tinted red: a failure. */
  | 'danger'
</script>
<script lang="ts">
import clsx from 'clsx';
import css from "../ported/packages/client/ui-primitives/src/client/Tag.module.css";
let { tone = 'outline', className, children } = $props();
</script>
{#snippet controlContent(node)}{#if typeof node === "function"}{@render node()}{:else if Array.isArray(node)}{#each node as part}{@render controlContent(part)}{/each}{:else if typeof node === "string" || typeof node === "number" || typeof node === "bigint"}{node}{/if}{/snippet}
<span class={clsx(css.tag, className)} data-tone={tone}>{@render controlContent(children)}</span>
