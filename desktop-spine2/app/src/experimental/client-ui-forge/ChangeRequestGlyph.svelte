<!-- Port of ChangeRequestGlyph in client-ui-forge/src/client/glyphs.tsx: a change request in its lifecycle shape. -->
<script module>
  /** Center of each shape's head branch end, which a checks mark covers. */
  const HEAD = { open: [12, 12.5], unknown: [12, 12.5], blocked: [12, 12.5], draft: [12, 12.5], merged: [11.5, 8], closed: [12, 12.5] };
</script>
<script>
  import clsx from 'clsx';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/Forge.module.css';
  let { tone, tinted = true, size = 15, label, checks } = $props();
  const named = $derived(label === undefined ? { 'aria-hidden': true } : { role: 'img', 'aria-label': label });
</script>
<svg width={size} height={size} viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width={1.3} stroke-linecap="round" stroke-linejoin="round" class={clsx(css.glyph, tinted && css.tinted)} data-tone={tone} data-forge-glyph={tone} {...named}>{#if tone === 'open' || tone === 'unknown'}<circle cx="4" cy="3.5" r="1.6" /><circle cx="4" cy="12.5" r="1.6" /><circle cx="12" cy="12.5" r="1.6" /><path d="M4 5.1V10.9" /><path d="M12 10.9V5.5C12 4.4 11.1 3.5 10 3.5H8.2" /><path d="M9.6 1.9L8 3.5L9.6 5.1" />{:else if tone === 'blocked'}<path d="M2.6 2.1L5.4 4.9M5.4 2.1L2.6 4.9" /><circle cx="4" cy="12.5" r="1.6" /><circle cx="12" cy="12.5" r="1.6" /><path d="M4 5.6V10.9" /><path d="M12 10.9V5.5C12 4.4 11.1 3.5 10 3.5H8.2" /><path d="M9.6 1.9L8 3.5L9.6 5.1" />{:else if tone === 'draft'}<circle cx="4" cy="3.5" r="1.6" /><circle cx="4" cy="12.5" r="1.6" /><circle cx="12" cy="12.5" r="1.6" /><path d="M4 5.1V10.9M12 10.4V9.6M12 7.9V7.1M12 5.4V4.6" />{:else if tone === 'merged'}<circle cx="4.5" cy="3.5" r="1.6" /><circle cx="4.5" cy="12.5" r="1.6" /><circle cx="11.5" cy="8" r="1.6" /><path d="M4.5 5.1V10.9M4.5 5.1C4.5 7 6.5 8 9.9 8" />{:else if tone === 'closed'}<circle cx="4" cy="3.5" r="1.6" /><circle cx="4" cy="12.5" r="1.6" /><circle cx="12" cy="12.5" r="1.6" /><path d="M4 5.1V10.9M12 10.9V7.1M10.4 1.9L13.6 5.1M13.6 1.9L10.4 5.1" />{/if}{#if checks !== undefined}<circle cx={HEAD[tone][0]} cy={HEAD[tone][1]} r="2.3" stroke="none" class={css.checksMark} data-checks={checks} />{/if}</svg>
