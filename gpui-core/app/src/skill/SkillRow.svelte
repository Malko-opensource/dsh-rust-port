<!-- Port of SkillRow in packages/client/ui-skill/src/client/SkillRow.tsx: one `skill` tool call as an accent summary
     and instructions disclosure (keyed toolview payload plus the skill locale seat). A preparing call shows only the
     shimmering title; a started call is StartedSkillRow.svelte (the original's StartedSkillRow). -->
<script>
  import TextShimmer from '../primitives/TextShimmer.svelte';
  import {IconSkillOutlineRegular} from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../ported/packages/client/ui-skill/src/client/SkillRow.module.css';
  import StartedSkillRow from './StartedSkillRow.svelte';

  let props = $props();
</script>
{#if props.phase === 'preparing'}<div class={css.card} data-tool="skill" data-state="preparing"><div class={css.row}><span
  class={css.leading}><IconSkillOutlineRegular size={14} /></span><span class={css.visuallyHidden}>{props.t('row.preparing')}</span><TextShimmer
  active className={css.title} children={props.t('row.title')} /></div></div>{:else}<StartedSkillRow {...props} />{/if}
