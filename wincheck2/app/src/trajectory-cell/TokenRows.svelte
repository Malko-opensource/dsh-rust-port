<script>
import css from "../ported/packages/client/ui-trajectory/src/client/TrajectoryTable.module.css";
let { cell, t } = $props();
const content = $derived(cell.output !== undefined && cell.think !== undefined
        ? Math.max(0, cell.output - cell.think)
        : undefined);
</script>
<div><dt>{t('usage.tokens')}</dt><dd>{#if cell.output === undefined}{'—'}{:else}{t('unit.tokens', { value: cell.output })}{/if}</dd></div>{#if cell.think !== undefined}<div class={css.requestTokenDetail}><dt>{t('usage.reasoning')}</dt><dd>{t('unit.tokens', { value: cell.think })}</dd></div>{/if}{#if content !== undefined}<div class={css.requestTokenDetail}><dt>{t('usage.content')}</dt><dd>{t('unit.tokens', { value: content })}</dd></div>{/if}
