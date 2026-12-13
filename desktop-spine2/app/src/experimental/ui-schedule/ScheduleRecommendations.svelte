<!-- Port of packages/client/ui-schedule/src/client/ScheduleRecommendations.tsx: the built-in task recommendations under
     the empty task catalog, a two-column grid of tiles with title, description, and default run time; choosing one
     prefills a new Session. -->
<script module>
  import {
    BranchGlyph, CalendarCheckGlyph, CloudSunGlyph, DumbbellGlyph, IssueGlyph, NewspaperGlyph, PluginCheckGlyph, SunriseGlyph,
  } from '../../projected-ui/packages/client/ui-schedule/src/client/RecommendationArtwork/index.js';
  const RECOMMENDATIONS = [
    { id: 'dailyBrief', Glyph: SunriseGlyph },
    { id: 'weeklyReview', Glyph: CalendarCheckGlyph },
    { id: 'issueScan', Glyph: IssueGlyph },
    { id: 'pluginCompat', Glyph: PluginCheckGlyph },
    { id: 'topicTracking', Glyph: NewspaperGlyph },
    { id: 'branchCleanup', Glyph: BranchGlyph },
    { id: 'weather', Glyph: CloudSunGlyph },
    { id: 'workout', Glyph: DumbbellGlyph },
  ];
</script>
<script>
  import { IconClockOutlineRegular, IconPlusOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import Button from '../../primitives/Button.svelte';
  import css from '../../ported/packages/client/ui-schedule/src/client/TaskManagerPage.module.css';
  let { t, onUse } = $props();
  const baseId = $props.id();
</script>
<section class={css.recommendations} aria-labelledby={`${baseId}-heading`} data-testid="schedule-recommendations"><h2 id={`${baseId}-heading`} class={css.recommendationsHeading}>{t('recommend.heading')}</h2><ul class={css.recommendationGrid}>{#each RECOMMENDATIONS as { id, Glyph } (id)}<li><Button className={css.recommendation} aria-label={t(`recommend.${id}.title`)} aria-describedby={`${baseId}-${id}-description ${baseId}-${id}-schedule`} onClick={() => { onUse(t(`recommend.${id}.prompt`)); }}><span class={css.tile}><Glyph className={css.tileGlyph} /><IconPlusOutlineRegular className={css.tilePlus} size={18} /></span><span class={css.recommendationContent}><span class={css.recommendationTitle}>{t(`recommend.${id}.title`)}</span><span class={css.recommendationDetails}><span id={`${baseId}-${id}-description`} class={css.recommendationDescription}>{t(`recommend.${id}.description`)}</span><span id={`${baseId}-${id}-schedule`} class={css.recommendationWhen}><IconClockOutlineRegular className={css.whenGlyph} size={14} />{t(`recommend.${id}.schedule`)}</span></span></span></Button></li>{/each}</ul></section>
