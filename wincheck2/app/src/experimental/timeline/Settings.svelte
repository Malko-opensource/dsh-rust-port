<script module>
import { reportPeriods } from './periods.js';
/** Materialize previous per-rollup overrides before saving level-specific instructions. */
export function editableSettings(value) {
  const periods = reportPeriods(value);
  return {
    language: value.language,
    progressDecimals: value.progressDecimals,
    segmentedProgress: value.segmentedProgress,
    allowTodo: value.allowTodo,
    autoOpenSidebar: value.autoOpenSidebar,
    reminderIterations: value.reminderIterations,
    reportsEnabled: value.reportsEnabled,
    taskPrompt: value.taskPrompt,
    summaryPrompt: value.summaryPrompt,
    periods,
    levelPrompts: periods.map((_, index) => value.levelPrompts[index] ?? ''),
  };
}
</script>
<script>
// Port of Settings (Settings.tsx): Timeline settings on its plugin detail page.
import Button from '../../primitives/Button.svelte';
import Switch from '../../primitives/Switch.svelte';
import { IconPlusOutlineRegular, IconTrashOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
import { HISTORY_MS, languages, languageText, outputLanguages, MINUTE_MS, PROMPT_LIMIT, progressPrecisions } from '../../ported/packages/experimental/timeline/src/policy.ts';
import OptionHelp from '../../projected-ui/packages/experimental/timeline/src/client/Settings/OptionHelp.svelte';
import defaults from './defaults.js';
import { formatPeriod, validReportPeriods } from './periods.js';
let { useSettings, useLocale, useStore, actions, save, t } = $props();
const field = $props.id();
const locale = $derived(useLocale(value => value.active));
const source = $derived(useSettings(value => value));
const state = $derived(useStore(value => value));
let pending = false;
const draft = $derived(state.draft);
const value = $derived(state.draft ?? (source.value === undefined ? undefined : editableSettings(source.value)));
const periods = $derived(value?.periods ?? []);
const lastPeriod = $derived(periods.at(-1) ?? 0);
const level = $derived(Math.min(state.level, periods.length - 1));
const selectedPeriod = $derived(periods[level]);
const summaryPrompt = $derived((level < 0 ? value?.summaryPrompt : value?.levelPrompts[level]) ?? '');
const unitAt = (index, period) => state.units[index] ?? (period >= 3600000 && period % 3600000 === 0 ? 'hour' : 'minute');
const edit = (current, patch) => {
  actions.update({ draft: { ...current, ...patch }, revision: state.draft === null ? source.revision : state.revision, messageKey: null });
};
const submit = async (next) => {
  if (pending) return;
  pending = true;
  actions.update({ saving: true, messageKey: null });
  try {
    const accepted = await save(next, state.revision);
    actions.update(accepted ? { draft: null, messageKey: 'saved' } : { messageKey: 'saveFailed' });
  } catch {
    actions.update({ messageKey: 'saveFailed' });
  } finally {
    pending = false;
    actions.update({ saving: false });
  }
};
const invalidReminder = $derived(value !== undefined && (!Number.isSafeInteger(value.reminderIterations) || value.reminderIterations < 1));
const invalid = $derived(value !== undefined && (invalidReminder || !languages.includes(value.language) ||
  !progressPrecisions.includes(value.progressDecimals) || !validReportPeriods(periods) || value.taskPrompt.length > PROMPT_LIMIT ||
  !value.summaryPrompt.trim() || value.summaryPrompt.length > PROMPT_LIMIT || value.levelPrompts.some(prompt => prompt.length > PROMPT_LIMIT)));
const off = $derived(state.saving || !source.writable);
// React keeps a controlled field's default value (value attribute / text content) equal to its value.
const syncDefault = text => (node) => { node.defaultValue = String(text); };
</script>
{#snippet promptCount(length)}<div class="timeline-prompt-foot timeline-muted">{`${length.toLocaleString(locale)} / ${PROMPT_LIMIT.toLocaleString(locale)}`}</div>{/snippet}
<div class="dsh-timeline timeline-settings"><header class="timeline-page-header"><div class="timeline-page-title"><h2>{t('settings')}</h2><div class="timeline-save-actions"><span role="status" class={state.messageKey === 'saveFailed' ? 'timeline-error' : 'timeline-muted'}>{value === undefined ? '' : state.messageKey === null ? (state.draft === null ? t('upToDate') : t('unsaved')) : t(state.messageKey)}</span>{#if state.draft !== null}<Button disabled={state.saving} onClick={() => { actions.update({ draft: null, messageKey: null }); }}>{t('discard')}</Button>{/if}<Button className="timeline-primary" disabled={state.draft === null || state.saving || invalid || !source.writable} onClick={draft === null ? undefined : () => { void submit(draft); }}>{t(state.saving ? 'saving' : 'save')}</Button></div></div></header>{#if value === undefined}<p role="status">{t(source.status === 'loading' ? 'loading' : 'settingsUnavailable')}</p>{:else}<section class="timeline-settings-section" aria-label={t('general')}><h2>{t('general')}</h2><div class="timeline-config-controls"><div class="timeline-setting"><div class="timeline-setting-label"><label for={`${field}-language`}>{t('language')}</label><OptionHelp text={t('languageHint')} /></div><select id={`${field}-language`} value={value.language} disabled={off} onchange={(event) => { const language = languages.find(item => item === event.currentTarget.value); if (language !== undefined) edit(value, { language }); }}><option value="ui">{t('followAppLanguage')}</option><option value="chat">{t('followChatLanguage')}</option>{#each outputLanguages as language (language)}<option value={language}>{languageText[language].label}</option>{/each}</select></div><div class="timeline-setting"><div class="timeline-setting-label"><label for={`${field}-decimals`}>{t('progressDecimals')}</label><OptionHelp text={t('progressDecimalsHint')} /></div><select id={`${field}-decimals`} value={String(value.progressDecimals)} disabled={off} onchange={(event) => { const progressDecimals = progressPrecisions.find(precision => String(precision) === event.currentTarget.value); if (progressDecimals !== undefined) edit(value, { progressDecimals }); }}>{#each progressPrecisions as precision (precision)}<option value={String(precision)}>{precision}</option>{/each}</select></div><div class="timeline-switch-control"><div class="timeline-setting-label"><span>{t('segmentedProgress')}</span><OptionHelp text={t('segmentedProgressHint')} /></div><div class="timeline-switch-row"><Switch checked={value.segmentedProgress} label={t('segmentedProgress')} disabled={off} onChange={(segmentedProgress) => { edit(value, { segmentedProgress }); }} /></div></div></div></section><section class="timeline-settings-section" aria-label={t('taskTracking')}><h2>{t('taskTracking')}</h2><div class="timeline-config-controls"><div class="timeline-switch-control"><div class="timeline-setting-label"><span>{t('replaceTodo')}</span><OptionHelp text={t('replaceTodoHint')} /></div><div class="timeline-switch-row"><Switch checked={!value.allowTodo} label={t('replaceTodo')} disabled={off} onChange={(replaceTodo) => { edit(value, { allowTodo: !replaceTodo }); }} /></div></div><div class="timeline-switch-control"><div class="timeline-setting-label"><span>{t('autoOpenSidebar')}</span><OptionHelp text={t('autoOpenSidebarHint')} /></div><div class="timeline-switch-row"><Switch checked={value.autoOpenSidebar} label={t('autoOpenSidebar')} disabled={off} onChange={(autoOpenSidebar) => { edit(value, { autoOpenSidebar }); }} /></div></div><div class="timeline-setting"><div class="timeline-setting-label"><label for={`${field}-reminder`}>{t('reminderIterations')}</label><OptionHelp text={t('reminderHint')} /></div><span class="timeline-reminder-input"><input id={`${field}-reminder`} type="number" min={1} max={Number.MAX_SAFE_INTEGER} step={1} value={value.reminderIterations} {@attach syncDefault(value.reminderIterations)} aria-invalid={String(invalidReminder)} disabled={off} oninput={(event) => { edit(value, { reminderIterations: Number(event.currentTarget.value) }); }} /><span>{t('iterations')}</span></span></div></div></section>{#if invalid}<p role="alert" class="timeline-error">{t(invalidReminder ? 'invalidReminder' : 'invalidSettings')}</p>{/if}{#if !source.writable}<p role="status" class="timeline-muted">{t('settingsReadOnly')}</p>{/if}<section class="timeline-settings-section" aria-label={t('progressReports')}><h2>{t('progressReports')}</h2><div class="timeline-switch-control"><div class="timeline-setting-label"><span>{t('reportsEnabled')}</span><OptionHelp text={t('reportsEnabledHint')} /></div><div class="timeline-switch-row"><Switch checked={value.reportsEnabled} label={t('reportsEnabled')} disabled={off} onChange={(reportsEnabled) => { edit(value, { reportsEnabled }); }} /></div></div><div class="timeline-config-layout"><section class="timeline-levels" aria-label={t('hierarchy')}><h3 class="timeline-setting-label">{t('hierarchy')}<OptionHelp text={t('hierarchyHint')} /></h3><button class="timeline-global-choice" aria-pressed={String(level === -1)} onclick={() => { actions.update({ level: -1 }); }}><strong>{t('globalPrompt')}</strong><small>{t('globalPromptHint')}</small></button><div class="timeline-level-list">{#each periods as period, index (index)}<div class="timeline-level-row" data-level={index}><button class="timeline-level-choice" aria-pressed={String(level === index)} onclick={() => { actions.update({ level: index }); }}><span class="timeline-level-marker" aria-hidden="true">{index + 1}</span><span><strong>{formatPeriod(period)}</strong><small>{`${t('level')} ${index + 1}`}</small></span></button><div class="timeline-period-input"><input aria-label={`${t('period')} ${index + 1}`} type="number" min={unitAt(index, period) === 'hour' ? 1 / 60 : 1} step="any" value={period / (unitAt(index, period) === 'hour' ? 3600000 : MINUTE_MS)} {@attach syncDefault(period / (unitAt(index, period) === 'hour' ? 3600000 : MINUTE_MS))} disabled={off} oninput={(event) => { edit(value, { periods: periods.map((item, position) => position === index ? Math.round(Number(event.currentTarget.value) * (unitAt(index, period) === 'hour' ? 3600000 : MINUTE_MS)) : item) }); }} /><select aria-label={`${t('unit')} ${index + 1}`} value={unitAt(index, period)} disabled={off} onchange={(event) => { const unit = event.currentTarget.value === 'hour' ? 'hour' : 'minute'; actions.update({ units: periods.map((item, position) => position === index ? unit : unitAt(position, item)) }); }}><option value="minute">{t('minutes')}</option><option value="hour">{t('hours')}</option></select></div><Button className="timeline-icon-button timeline-delete" aria-label={`${t('removeLevel')} ${index + 1}`} title={`${t('removeLevel')} ${index + 1}`} disabled={periods.length <= 1 || off} onClick={() => {
  // Read this render's values before the edit changes the store, as the original's closure does.
  const current = level, units = periods.map((item, position) => unitAt(position, item)).filter((_, position) => position !== index);
  edit(value, { periods: periods.filter((_, position) => position !== index), levelPrompts: value.levelPrompts.filter((_, position) => position !== index) });
  actions.update({ level: current === index ? -1 : current > index ? current - 1 : current, units });
}}><IconTrashOutlineRegular size={17} /></Button></div>{/each}<button class="timeline-add-level" aria-label={t('addLevel')} title={t('addLevel')} disabled={periods.length >= 5 || lastPeriod >= HISTORY_MS || invalid || off} onclick={() => {
  const added = periods.length;
  edit(value, { periods: [...periods, Math.min(lastPeriod * 2, HISTORY_MS)], levelPrompts: [...value.levelPrompts, ''] });
  actions.update({ level: added });
}}><IconPlusOutlineRegular size={20} /></button></div></section><section class="timeline-prompt-editor" aria-label={t('prompt')}><div class="timeline-heading"><div><h3>{selectedPeriod === undefined ? t('globalPrompt') : `${t('levelSummary', { level: level + 1, period: formatPeriod(selectedPeriod) })} ${t('levelPrompt')}`}</h3></div><Button disabled={off} title={level < 0 ? t('resetPrompt') : t('resetLevelHint')} onClick={() => { edit(value, level < 0 ? { summaryPrompt: defaults.summaryPrompt } : { levelPrompts: value.levelPrompts.map((prompt, index) => index === level ? '' : prompt) }); }}>{t('resetPrompt')}</Button></div><p class="timeline-muted">{t(level < 0 ? 'basePromptHint' : 'rollupPromptHint')}</p><textarea aria-label={t('prompt')} spellcheck="false" maxlength={PROMPT_LIMIT} value={summaryPrompt} {@attach syncDefault(summaryPrompt)} placeholder={level < 0 ? undefined : t('levelPromptPlaceholder')} disabled={off} oninput={(event) => { edit(value, level < 0 ? { summaryPrompt: event.currentTarget.value } : { levelPrompts: value.levelPrompts.map((prompt, index) => index === level ? event.currentTarget.value : prompt) }); }}></textarea>{@render promptCount(summaryPrompt.length)}</section></div></section><section class="timeline-settings-section timeline-task-prompt" aria-label={t('taskPrompt')}><div class="timeline-heading"><h2>{t('taskPrompt')}</h2><Button aria-label={`${t('resetPrompt')}: ${t('taskPrompt')}`} disabled={off} onClick={() => { edit(value, { taskPrompt: defaults.taskPrompt }); }}>{t('resetPrompt')}</Button></div><p class="timeline-muted">{t('taskPromptHint')}</p><div><textarea aria-label={t('taskPrompt')} rows={4} spellcheck="false" maxlength={PROMPT_LIMIT} value={value.taskPrompt} {@attach syncDefault(value.taskPrompt)} disabled={off} oninput={(event) => { edit(value, { taskPrompt: event.currentTarget.value }); }}></textarea>{@render promptCount(value.taskPrompt.length)}</div></section>{/if}</div>
