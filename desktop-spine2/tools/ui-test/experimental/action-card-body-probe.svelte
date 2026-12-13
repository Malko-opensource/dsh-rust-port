<!-- action-cards-parity.test.js: a kind's card body, the same markup as the test's React body. `mode` 'fallback' renders
     the frame's fallback, as a body whose schema rejects the card's details does. -->
<script>
  let { summary, fallback, act, t, Folded, decision, mode, log } = $props();
</script>
{#if mode === 'fallback'}{@render fallback()}{:else}<div data-body="probe" data-phase={decision?.phase}>{@render summary()}<button type="button"
  onclick={() => { void act('start', { value: 'x' }).then((result) => { log.push('body result ' + JSON.stringify(result)); }); }}>{t('start')}</button><Folded
  text={'Details '.repeat(40)} expandLabel="more" collapseLabel="less" /></div>{/if}
