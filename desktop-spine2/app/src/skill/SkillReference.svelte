<!-- Port of packages/client/ui-skill/src/client/SkillReference.tsx: skill-reference presentation with activation owned
     by this keyed entry's Session injection. Previews omit activation even when the entry has an injected action. -->
<script>
  import ReferenceChip from '../primitives/ReferenceChip.svelte';

  /** Resolved node, raw token, interaction mode, and the Session-bound preview action. */
  let {node, raw, interactive, openSkill} = $props();
</script>
<ReferenceChip appearance="skill" label={`/${node.data.name}`} title={raw}
  {...(interactive ? {onActivate: () => { openSkill(node.data.name); }} : {})} />
