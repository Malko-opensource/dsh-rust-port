<!-- action-cards-mount.test.js: a kind's body registered through ctx.actionCards, with its own locale namespace. -->
<script>
  let { summary, act, t, Folded, decision } = $props();
</script>
<div data-kind-body={decision?.phase ?? 'new'}>{@render summary()}<button type="button" onclick={() => { void act('create', { slot: 'page' }); }}>{t('create')}</button><Folded
  text="Short details" expandLabel="more" collapseLabel="less" /></div>
