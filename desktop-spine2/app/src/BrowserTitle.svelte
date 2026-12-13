<script>
  import { IconGlobeOutlineRegular } from "./ported/packages/client/ui-primitives/src/client/icons/index.ts";
  import css from "./ported/packages/client/ui-sidebar-browser/src/client/view/Browser.module.css";
  import { currentBrowserTarget } from "./ported/packages/client/ui-sidebar-browser/src/client/browser/BrowserPersistence.ts";
  let { useTabInfo, useStore } = $props();
  const tab = $derived(useTabInfo().tab);
  const entry = $derived(useStore(state => currentBrowserTarget(state.byTab[tab.id])));
</script>

<IconGlobeOutlineRegular className={css.titleIcon}></IconGlobeOutlineRegular>{entry?.title ?? tab.title}
