<script>
import css from "../ported/packages/client/ui-trajectory/src/client/TrajectoryTable.module.css";
function inputTotal(usage) {
    if (usage.input === undefined
        && usage.cacheRead === undefined
        && usage.cacheWrite === undefined)
        return undefined;
    return (usage.input ?? 0) + (usage.cacheRead ?? 0) + (usage.cacheWrite ?? 0);
}
let { usage, t } = $props();
</script>
{#if usage === undefined}
<p class={css.noPayload}>{t('usage.notReported')}</p>
{:else}
{@const totalInput = inputTotal(usage)}
{@const otherOutput = usage.output !== undefined && usage.reasoning !== undefined
        ? usage.output - usage.reasoning
        : undefined}
<dl class={css.overview}>{#if totalInput !== undefined}<div><dt>{t('usage.input')}</dt><dd>{t('unit.tokens', { value: totalInput })}</dd></div>{/if}{#if usage.cacheRead !== undefined}<div class={css.requestTokenDetail}><dt>{t('usage.cached')}</dt><dd>{t('unit.tokens', { value: usage.cacheRead })}</dd></div>{/if}{#if usage.cacheWrite !== undefined}<div class={css.requestTokenDetail}><dt>{t('usage.cacheCreated')}</dt><dd>{t('unit.tokens', { value: usage.cacheWrite })}</dd></div>{/if}{#if usage.input !== undefined}<div class={css.requestTokenDetail}><dt>{t('usage.other')}</dt><dd>{t('unit.tokens', { value: usage.input })}</dd></div>{/if}{#if usage.output !== undefined}<div><dt>{t('usage.output')}</dt><dd>{t('unit.tokens', { value: usage.output })}</dd></div>{/if}{#if usage.reasoning !== undefined}<div class={css.requestTokenDetail}><dt>{t('usage.reasoning')}</dt><dd>{t('unit.tokens', { value: usage.reasoning })}</dd></div>{/if}{#if otherOutput !== undefined}<div class={css.requestTokenDetail}><dt>{t('usage.content')}</dt><dd>{t('unit.tokens', { value: otherOutput })}</dd></div>{/if}</dl>
{/if}
