<script>
import { IconSettingsOutlineMedium } from "../../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import css from "../../ported/packages/client/ui-settings-general/src/client/chrome.module.css";
let { wide, t } = $props();

</script>
<IconSettingsOutlineMedium size={wide ? 16 : 18}></IconSettingsOutlineMedium>{#snippet conditional0(left)}{#if left}<span class={css.triggerLabel}>{t('trigger')}</span>{:else if typeof left==="number" || typeof left==="bigint"}{left}{/if}{/snippet}{@render conditional0(wide)}
