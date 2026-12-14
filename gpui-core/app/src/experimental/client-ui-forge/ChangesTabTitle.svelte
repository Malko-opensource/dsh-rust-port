<!-- Port of client-ui-forge/src/client/ChangesTabTitle.tsx: chip title of a changes tab. -->
<script>
  import { IconFilesDiffOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { changesTitle, parseChangesAddress } from '../../client-modules/packages/experimental/client-ui-forge/src/client/changes-address.js';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/Forge.module.css';
  let { useTabInfo, t } = $props();
  const tab = $derived(useTabInfo().tab);
  const target = $derived(parseChangesAddress(tab.contentId));
</script>
<span class={css.titleIcon}><IconFilesDiffOutlineRegular size={16} /></span><span class={css.titleText}>{target === undefined ? tab.title : changesTitle(target.source, t)}</span>
