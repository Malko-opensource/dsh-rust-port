<!-- Port of packages/client/ui-schedule/src/client/DatePicker.tsx: the month grid picker for one staged Run date value.
     The picker owns only the panel; the row renders the read-only trigger. -->
<script module>
  /** An ISO calendar date. */
  const ISO_DATE = /^(\d{4})-(\d{2})-(\d{2})$/;
  /** Weekday column headings, Monday first. */
  const WEEKDAY_KEYS = [
    'frequency.weekday.1', 'frequency.weekday.2', 'frequency.weekday.3', 'frequency.weekday.4',
    'frequency.weekday.5', 'frequency.weekday.6', 'frequency.weekday.7',
  ];
  /** Day steps of the grid's arrow keys. */
  const STEP_BY_KEY = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -7, ArrowDown: 7 };
  /** The month and day a value names, or today for a value that names none. */
  function viewOf(date) {
    const match = ISO_DATE.exec(date);
    if (match === null) {
      const today = new Date();
      return { year: today.getFullYear(), month: today.getMonth(), day: today.getDate() };
    }
    return { year: Number(match[1]), month: Number(match[2]) - 1, day: Number(match[3]) };
  }
  function pad(value) {
    return String(value).padStart(2, '0');
  }
  /** Number of days in one month. */
  function daysIn(view) {
    return new Date(Date.UTC(view.year, view.month + 1, 0)).getUTCDate();
  }
  /** The view moved by whole months, its day clamped into the target month. */
  function shiftMonth(view, step) {
    const months = view.year * 12 + view.month + step;
    const moved = { year: Math.floor(months / 12), month: months % 12 };
    return { ...moved, day: Math.min(view.day, daysIn(moved)) };
  }
  /** ISO date of one day of a month. */
  function isoOf(view, day) {
    return `${view.year}-${pad(view.month + 1)}-${pad(day)}`;
  }
</script>
<script>
  import { untrack } from 'svelte';
  import clsx from 'clsx';
  import { IconChevronLeftOutlineRegular, IconChevronRightOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import PickerPopover from './PickerPopover.svelte';
  import css from '../../ported/packages/client/ui-schedule/src/client/DatePicker.module.css';
  let { open, anchorRef, anchorName, value, onPick, onClose, t } = $props();
  const refs = new Map();
  let view = $state.raw(untrack(() => viewOf(value)));

  // Opening returns to the stored day, so the grid starts where the row does.
  $effect(() => {
    if (!open) return;
    untrack(() => { view = viewOf(value); });
  });

  // The focused day owns the keyboard, and a pick leaves it on that day.
  $effect(() => {
    if (!open) return;
    const { day } = view;
    untrack(() => { refs.get(String(day))?.focus(); });
  });

  /** Stage one day of the shown month and leave the keyboard on it. */
  const pick = (day) => {
    const shown = view;
    view = { ...view, day };
    onPick(isoOf(shown, day));
  };

  /** Move the focused cell inside the month, or stage the day it is on. */
  const onCellKeyDown = (event, day) => {
    if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      pick(day);
      return;
    }
    const step = STEP_BY_KEY[event.key] ?? 0;
    if (step === 0) return;
    event.preventDefault();
    const last = daysIn(view);
    view = { ...view, day: Math.min(Math.max(day + step, 1), last) };
  };

  const register = key => (node) => {
    refs.set(key, node);
    return () => { if (refs.get(key) === node) refs.delete(key); };
  };

  const today = $derived.by(() => { void value; void view; return new Date(); });
  const todayIso = $derived(isoOf({ year: today.getFullYear(), month: today.getMonth() }, today.getDate()));
  const offset = $derived((new Date(Date.UTC(view.year, view.month, 1)).getUTCDay() + 6) % 7);
  const total = $derived(daysIn(view));
  const weeks = $derived(Array.from({ length: Math.ceil((offset + total) / 7) }, (_value, week) => week));
  const monthTitle = $derived(new Intl.DateTimeFormat(t('time.locale'), {
    month: 'long', year: 'numeric', timeZone: 'UTC',
  }).format(Date.UTC(view.year, view.month, 1)));
</script>
<PickerPopover {open} {anchorRef} {anchorName} label={t('timing.date')} className={css.calendar} {onClose}>
  <div class={css.head}><button type="button" class={css.nav} aria-label={t('timing.prevMonth')} onclick={() => { view = shiftMonth(view, -1); }}><IconChevronLeftOutlineRegular /></button><span class={css.title} aria-live="polite">{monthTitle}</span><button type="button" class={css.nav} aria-label={t('timing.nextMonth')} onclick={() => { view = shiftMonth(view, 1); }}><IconChevronRightOutlineRegular /></button></div><div class={css.grid} role="grid" aria-label={monthTitle}><div role="row" class={css.week}>{#each WEEKDAY_KEYS as key (key)}<div role="columnheader" class={css.weekday}>{t(key)}</div>{/each}</div>{#each weeks as week (week)}<div role="row" class={css.week}>{#each Array.from({ length: 7 }, (_value, column) => week * 7 + column - offset + 1) as day (day)}{#if day < 1 || day > total}<div role="gridcell" aria-hidden="true" class={css.blank}></div>{:else}<div {@attach register(String(day))} role="gridcell" aria-selected={isoOf(view, day) === value} aria-current={isoOf(view, day) === todayIso ? 'date' : undefined} tabindex={day === view.day ? 0 : -1} class={clsx(css.cell, isoOf(view, day) === value && css.selected)} onclick={() => { pick(day); }} onkeydown={(event) => { onCellKeyDown(event, day); }}>{day}</div>{/if}{/each}</div>{/each}</div>
</PickerPopover>
