<script>
// Port of ViewerBrandName (viewer-brand.tsx): LiveShare, its owner and the owner's DSH version, linked home.
import { snapshot } from '../../sidebar-snapshot.js';
import { identitySubjectLabel, LIVESHARE_VIEWER_GLOBAL } from './shared.js';
import { viewerContextFacts } from './viewer-context.js';
import css from '../../ported/packages/experimental/liveshare/src/client/viewer-brand.module.css';
let { t } = $props();
const target = globalThis[LIVESHARE_VIEWER_GLOBAL];
const basePath = target?.basePath ?? '';
const facts = $derived(snapshot(viewerContextFacts));
const owner = $derived(facts.owner
  ?? (facts.ownerSubjectId === undefined
    ? t('viewer.picker.ownerUnknown')
    : t('viewer.picker.subjectLabel', { label: identitySubjectLabel(facts.ownerSubjectId) })));
const ownerLine = $derived(t('viewer.sharedByShort', { owner }));
const version = $derived(facts.dshVersion === undefined
  ? undefined
  : `${t('viewer.picker.version')} ${facts.dshVersion.replace(/\+.*$/u, '')}`);
const relay = $derived(facts.relay === undefined ? undefined : t('viewer.relayVersion', { release: facts.relay }));
const title = $derived([
  ownerLine,
  facts.dshVersion === undefined ? undefined : `${t('viewer.picker.version')} ${facts.dshVersion}`,
  relay,
].filter(value => value !== undefined).join(' · '));
</script>
<a class={css.brand} href={`${basePath}/`} aria-label={t('viewer.home')} {title}><span class={css.top}><span class={css.wordmark}>{t('viewer.brand')}</span>{#if version !== undefined}<span class={css.version}>{version}</span>{/if}</span><span class={css.owner}>{ownerLine}</span></a>
