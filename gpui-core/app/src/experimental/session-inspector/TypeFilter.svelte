<script>
// Port of TypeFilter (views/TypeFilter.tsx): anchored type-filter editor with asynchronous suggestions and explicit
// confirmation. React onBlur (focusout) → onFocusOut on MenuSurface; useId → $props.id(); Portal is the
// document portal component a mounted Slot receives from useDocumentPortal().
import { tick } from 'svelte';
import MenuSurface from '../../primitives/MenuSurface.svelte';
import { nativeControlProps } from '../../primitives/control-dom.js';
import TypeFilterSVGMarkup from '../../projected-ui/packages/experimental/session-inspector/src/client/views/TypeFilter/TypeFilterSVGMarkup.svelte';
import css from '../../ported/packages/experimental/session-inspector/src/client/views/inspector.module.css';
let { value, suggest, apply, t, Portal } = $props();
let open = $state(false);
// svelte-ignore state_referenced_locally
let draft = $state(value);
let active = $state(-1);
let result = $state.raw();
let anchor = $state();
let panel = $state();
let input = $state();
const id = $props.id();
const listId = `${id}-types`;
const anchorName = `--dsh-type-filter-${id.replace(/[^\w-]/g, '')}`;
function close(restoreFocus) {
  open = false;
  if (restoreFocus) anchor?.focus({ preventScroll: true });
}
function commit(query) { apply(query); close(true); }
$effect(() => {
  if (!open || input == null) return;
  input.focus({ preventScroll: true });
  input.select();
});
$effect(() => {
  if (!open) return;
  const outside = (event) => {
    // Besides nodes, the listening window itself can be the target, and `contains` accepts only nodes.
    if (event.target === event.currentTarget) return;
    const target = event.target;
    if (!panel?.contains(target) && !anchor?.contains(target)) close(false);
  };
  const blur = () => { close(false); };
  window.addEventListener('pointerdown', outside, true);
  window.addEventListener('blur', blur);
  return () => {
    window.removeEventListener('pointerdown', outside, true);
    window.removeEventListener('blur', blur);
  };
});
$effect(() => {
  if (!open) return;
  const query = draft, source = suggest;
  let current = true;
  result = undefined;
  active = -1;
  void Promise.resolve().then(() => source(query)).then((items) => {
    if (current) result = { query, items };
  }, (error) => {
    if (current) result = { query, items: [], error: error instanceof Error ? error.message : String(error) };
  });
  return () => { current = false; };
});
const current = $derived(result?.query === draft ? result : undefined);
const items = $derived(current?.items ?? []);
const selected = $derived(active >= 0 && active < items.length ? active : -1);
$effect(() => {
  if (selected >= 0) panel?.querySelectorAll('[role="option"]')[selected]?.scrollIntoView({ block: 'nearest' });
});
function inputKeydown(event) {
  // Safari reports IME confirmation with 229 after isComposing clears.
  if (event.isComposing || event.keyCode === 229) return;
  if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
    event.preventDefault();
    active = items.length === 0 ? -1 : selected < 0 ? event.key === 'ArrowDown' ? 0 : items.length - 1
      : (selected + (event.key === 'ArrowDown' ? 1 : -1) + items.length) % items.length;
  } else if (event.key === 'Enter') {
    event.preventDefault();
    commit(items[selected] ?? draft);
  }
}
</script>
<button bind:this={anchor} style={nativeControlProps({ style: { anchorName } }).style} type="button" class={css.typeFilterButton} aria-label={t('filter.title')}
  title={value === '' ? t('filter.title') : `${t('filter.title')}: *${value}*`}
  aria-haspopup="dialog" aria-expanded={open} aria-pressed={value !== ''}
  onclick={() => {
    if (open) { close(true); return; }
    draft = value; result = undefined; active = -1; open = true;
  }}><TypeFilterSVGMarkup /></button>{#if open}<Portal><MenuSurface compact bind:element={panel} className={css.typeFilterPanel} role="dialog" aria-label={t('filter.title')}
  style={{ positionAnchor: anchorName }}
  onKeyDown={(event) => {
    if (event.key === 'Escape') { event.preventDefault(); event.stopPropagation(); close(true); }
  }}
  onFocusOut={(event) => {
    if (event.relatedTarget !== null && !event.currentTarget.contains(event.relatedTarget)
      && !anchor?.contains(event.relatedTarget)) close(false);
  }}>{#snippet children()}<div><input bind:this={input} class={css.typeFilterInput} value={draft} defaultValue={draft} role="combobox" aria-label={t('filter.input')}
      aria-autocomplete="list" aria-expanded="true" aria-controls={listId}
      aria-activedescendant={selected < 0 ? undefined : `${id}-option-${selected}`}
      placeholder={t('filter.placeholder')} oninput={(event) => { draft = event.currentTarget.value; active = -1; }}
      onkeydown={inputKeydown} /><div class={css.typeFilterHelp}>{t('filter.help')}</div><div id={listId} role="listbox" aria-label={t('filter.candidates')} aria-busy={current === undefined} class={css.typeFilterOptions}>{#each items as type, index (type)}<button id={`${id}-option-${index}`} type="button" role="option"
        aria-selected={selected === index} tabindex="-1" title={type}
        onpointerdown={(event) => { event.preventDefault(); }} onclick={() => { commit(type); }}>{type}</button>{/each}</div>{#if current === undefined}<div role="status">{t('filter.loading')}</div>{/if}{#if current?.error !== undefined}<div role="alert">{t('filter.failed')} {current.error}</div>{:else if current !== undefined && items.length === 0}<div role="status">{t('filter.noCandidates')}</div>{/if}<div class={css.typeFilterActions}><button type="button" onclick={() => { draft = ''; active = -1; input?.focus(); }}>{t('filter.clear')}</button><button type="button" onclick={() => { close(true); }}>{t('filter.cancel')}</button><button type="button" onclick={() => { commit(draft); }}>{t('filter.apply')}</button></div></div>{/snippet}</MenuSurface></Portal>{/if}
