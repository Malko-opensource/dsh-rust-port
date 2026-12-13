<!-- The glyphs of client-ui-forge/src/client/review-page/ReviewActivity.tsx, by name. -->
<script>
  import { IconBranchOutlineRegular, IconCheckCircleOutlineRegular, IconClockOutlineRegular, IconCloseCircleFillRegular, IconEditOutlineRegular, IconEyeOutlineRegular, IconUserOutlineRegular } from '../../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import ChangeRequestGlyph from '../ChangeRequestGlyph.svelte';
  let { name } = $props();
</script>
{#if name === 'commit'}<svg width={16} height={16} viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width={1.25} stroke-linecap="round" aria-hidden="true"><circle cx={8} cy={8} r={2.75} /><path d="M1.5 8h3.75M10.75 8h3.75" /></svg>{:else if name === 'check'}<IconCheckCircleOutlineRegular size={16} />{:else if name === 'edit'}<IconEditOutlineRegular size={16} />{:else if name === 'eye'}<IconEyeOutlineRegular size={16} />{:else if name === 'dismissed'}<IconCloseCircleFillRegular size={16} />{:else if name === 'branch'}<IconBranchOutlineRegular size={16} />{:else if name === 'clock'}<IconClockOutlineRegular size={16} />{:else if name === 'user'}<IconUserOutlineRegular size={16} />{:else if name === 'draft'}<ChangeRequestGlyph tone="draft" tinted={false} size={16} />{:else}<ChangeRequestGlyph tone={name} size={16} />{/if}
