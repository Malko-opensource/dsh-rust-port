<!-- Port of CheckGlyph in client-ui-forge/src/client/glyphs.tsx: the decorative outcome of one check. -->
<script>
  import clsx from 'clsx';
  import { IconCheckCircleFillRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/Forge.module.css';
  let { state, size = 16 } = $props();
  const tone = $derived({ success: css.pass, failure: css.fail, pending: css.running }[state]);
</script>
<span class={clsx(css.checkGlyph, tone)} data-forge-check={state} aria-hidden="true">{#if state === 'success'}<IconCheckCircleFillRegular {size} />{:else}<svg width={size} height={size} viewBox="0 0 16 16" fill="none"><circle cx="8" cy="8" r="7.25" stroke="currentColor" stroke-width={1.3} />{#if state === 'failure'}<path d="M5.9 5.9L10.1 10.1M10.1 5.9L5.9 10.1" stroke="currentColor" stroke-width={1.5} stroke-linecap="square" />{:else if state === 'pending'}<path d="M8 2.8A5.2 5.2 0 0 1 8 13.2Z" fill="currentColor" />{:else}<path d="M5.5 8H10.5" stroke="currentColor" stroke-width={1.5} stroke-linecap="round" />{/if}</svg>{/if}</span>
