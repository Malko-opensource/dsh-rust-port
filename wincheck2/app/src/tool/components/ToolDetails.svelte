<!-- Port of ToolDetails (packages/client/ui-tool/src/client/tool/components/ToolDetails.tsx:120-146): compact,
     read-only fields and lists for recorded Tool results, with local disclosures, copy controls and file navigation.
     `model` holds localized fields or list items (an empty list uses its empty label); `hasInspect` reserves space for
     the row's upper-right Inspect button; `t` is the conversation dictionary for shared Markdown and code controls;
     `onOpenFile` opens a recorded file location in the session workspace. -->
<script>
  import DetailItem from './DetailItem.svelte';
  import {IconChevronRightOutlineRegular} from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../../ported/packages/client/ui-tool/src/client/tool/components/ToolDetails.module.css';
  let {model, hasInspect = false, t, onOpenFile} = $props();
</script>
<div class={css.root} data-compact={model.compact || undefined} data-inspect={hasInspect || undefined}
  data-caption={model.caption !== undefined || undefined}>{#if model.caption !== undefined}<div class={css.caption}>{model.caption}</div>{/if}{#if model.items.length === 0}<p
  class={css.empty}>{model.empty}</p>{:else}<ul class={css.list}>{#each model.items as item}<DetailItem {item} {t} {onOpenFile} />{/each}</ul>{/if}{#if model.unchanged !== undefined}<details
  class={css.unchanged}><summary><IconChevronRightOutlineRegular />{model.unchanged.label}</summary><ul class={css.list}>{#each model.unchanged.items as item}<DetailItem
  {item} {t} {onOpenFile} />{/each}</ul></details>{/if}</div>
