<script>
import css from "../ported/packages/client/ui-trajectory/src/client/TrajectoryTable.module.css";
import UsageRows from "./UsageRows.svelte";
let { usage, cumulative, t } = $props();
</script>
<div class={css.usagePanel}><section class={css.usageGroup}><h4 class={css.usageHeading}>{t('usage.thisRequest')}</h4><UsageRows usage={usage} t={t}></UsageRows></section><section class={css.usageGroup}><h4 class={css.usageHeading}>{t('usage.sessionCumulative')}</h4><UsageRows usage={cumulative} t={t}></UsageRows></section></div>
