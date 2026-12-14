<!-- Port of Notice in client-ui-forge/src/client/ChangesTab.tsx: a status line of the changes view, with an optional action. -->
<script>
  import { IconInfoOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ChangesTab.module.css';
  let { children, action } = $props();
</script>
<div class={css.notice} role="status"><IconInfoOutlineRegular size={14} /><span>{@render children()}</span>{@render action?.()}</div>
