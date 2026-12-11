<script>
  import GuideFrame from './GuideFrame.svelte';
  import GuideEntryBox from './GuideEntryBox.svelte';
  import GuideMoreMenu from './GuideMoreMenu.svelte';
  import ForwardSlot from './ForwardSlot.svelte';
  import {guideChain,guideCardSlot,moreProps} from './guide-slots.js';
  import {visibleGuideEntries,describeGuideEntries,openGuideEntry} from './guide-cards.js';
  import css from './ported/packages/client/ui-sidebar-right/src/client/tabs/guide/GuideBody.module.css';
  let {useTabInfo,useGuideEntries,renderSlot,renderSlotChain,useShortcuts,useEntryPins,useEntryActions,setPinned,t}=$props();
  const shortcuts=$derived(useShortcuts(entries=>entries));
  const tab=$derived(useTabInfo().tab);
  const entries=$derived(useGuideEntries(entries=>entries));
  const unpinned=$derived(useEntryPins(ids=>ids));
  const hasEntryActions=$derived(useEntryActions(registered=>registered));
  const cards=$derived(visibleGuideEntries(entries,unpinned)), described=$derived(describeGuideEntries(cards));
  const open=kind=>openGuideEntry(tab,kind);
</script>
<ForwardSlot slot={guideChain(renderSlotChain,useTabInfo)}>
  {#snippet fallback()}
    <GuideFrame>
      {#each cards as entry (JSON.stringify([entry.providerId,entry.id]))}
        {@const description=described ? entry.description?.() : undefined}
        <div class={css.entryCell}>
          <ForwardSlot slot={guideCardSlot(renderSlot,entry,description,useTabInfo)}>
            {#snippet fallback()}<GuideEntryBox {entry} {described} shortcut={shortcuts.find(key=>key.id===entry.commandId)}
              onPick={selected=>open(selected.kind)}/>{/snippet}
          </ForwardSlot>
        </div>
      {/each}
      {#if hasEntryActions}<GuideMoreMenu {...moreProps(t,entries,unpinned,open,setPinned)} {renderSlot}/>{/if}
    </GuideFrame>
  {/snippet}
</ForwardSlot>
