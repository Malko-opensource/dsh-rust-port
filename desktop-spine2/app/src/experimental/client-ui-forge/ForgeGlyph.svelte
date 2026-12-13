<!-- Port of ForgeGlyph in client-ui-forge/src/client/glyphs.tsx: the code host's site mark on an action that opens it, or the leaving arrow. -->
<script module>
  /** The public host whose site mark stands for each forge family, self-hosted instances included. */
  const FORGE_SITE = { github: 'https://github.com', gitlab: 'https://gitlab.com' };
</script>
<script>
  import LinkIconRegular from '../../primitives/LinkIconRegular.svelte';
  import { IconRightUpOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  let { forge, size = 14 } = $props();
  const site = $derived(forge === null ? undefined : Object.hasOwn(FORGE_SITE, forge) ? FORGE_SITE[forge] : undefined);
</script>
{#if site === undefined}<IconRightUpOutlineRegular {size} />{:else}<LinkIconRegular kind="url" href={site} {size} />{/if}
