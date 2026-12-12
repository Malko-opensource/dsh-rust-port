<!-- Port of HideTestsSwitch in client-ui-forge/src/client/ReviewControls.tsx: the switch that hides test files, with its label. -->
<script>
  import Switch from '../../primitives/Switch.svelte';
  import Tooltip from '../../primitives/Tooltip.svelte';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ReviewControls.module.css';
  let { hidden, toggle, t } = $props();
</script>
<!-- A label forwards a click on its text to the switch, its first labelable descendant. -->
<Tooltip label={t('tests.hideHint')} side="bottom" delayMs={500}>{#snippet children(attach, events)}<label class={css.switch} data-forge-hide-tests="" use:attach {...events({})}><Switch checked={hidden} label={t('tests.hide')} onChange={toggle} /><span class={css.switchLabel} aria-hidden="true">{t('tests.hide')}</span></label>{/snippet}</Tooltip>
