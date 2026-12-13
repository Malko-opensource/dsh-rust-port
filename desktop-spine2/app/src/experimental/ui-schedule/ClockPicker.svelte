<!-- Port of packages/client/ui-schedule/src/client/ClockPicker.tsx: the three-column clock picker for one staged Run time
     value. The picker owns only the panel: the row renders the read-only trigger that shows the value, and its Escape
     guard closes the panel and hands focus back. -->
<script module>
  /** Padded two-digit clock values from zero through `count - 1`. */
  function padded(count) {
    return Array.from({ length: count }, (_value, index) => String(index).padStart(2, '0'));
  }
  /** The picker's columns in display order, each with the label row copy names it by. */
  const COLUMNS = [
    { label: 'timing.hour', options: padded(24) },
    { label: 'timing.minute', options: padded(60) },
    { label: 'timing.second', options: padded(60) },
  ];
  /** Leading hour and minute of a clock, with its optional whole seconds. */
  const CLOCK = /^(\d{2}):(\d{2})(?::(\d{2}))?/;
  /**
   * The `HH:MM:SS` clock a pick composes onto: a clock without seconds gains `:00`, fractional seconds drop, and a value
   * that states no clock at all starts from midnight.
   */
  function clockBase(value) {
    const match = CLOCK.exec(value);
    return match === null ? '00:00:00' : `${match[1]}:${match[2]}:${match[3] ?? '00'}`;
  }
  /** The picker's columns in display order, by position. */
  const COLUMN_INDICES = [0, 1, 2];
  /** Index of one column's option for one clock, or the first option for a value the column does not list. */
  function columnIndex(clock, column) {
    const options = COLUMNS[column].options;
    const start = column === 0 ? 0 : column * 3;
    return Math.max(0, options.indexOf(clock.slice(start, start + 2)));
  }
</script>
<script>
  import { untrack } from 'svelte';
  import clsx from 'clsx';
  import PickerPopover from './PickerPopover.svelte';
  import css from '../../ported/packages/client/ui-schedule/src/client/ClockPicker.module.css';
  let { open, anchorRef, anchorName, value, onPick, onClose, seconds = true, t } = $props();
  const columns = $derived(seconds ? COLUMNS : COLUMNS.slice(0, 2));
  const refs = new Map();
  const base = $derived(clockBase(value));
  const picked = $derived([base.slice(0, 2), base.slice(3, 5), base.slice(6, 8)]);
  // Each column keeps one focusable entry: the row its own value occupies, so the keyboard reaches minutes and seconds,
  // and each column's arrows walk from the value it shows. The live cursor adds the row the keyboard moved onto while it
  // stays inside that column.
  const columnIndices = $derived(COLUMN_INDICES.map(column => columnIndex(base, column)));
  let cursor = $state.raw(untrack(() => ({ column: 0, index: columnIndex(clockBase(value), 0) })));

  // Opening starts on the clock the row shows, with every column scrolled to that value.
  $effect(() => {
    if (!open) return;
    untrack(() => {
      cursor = { column: 0, index: columnIndex(clockBase(value), 0) };
      for (const column of COLUMN_INDICES) {
        refs.get(`${column}:${columnIndex(clockBase(value), column)}`)?.scrollIntoView({ block: 'nearest' });
      }
    });
  });

  // The cursor owns the keyboard: a pick, an arrow, or the open itself moves the highlight and takes focus with it.
  $effect(() => {
    if (!open) return;
    const { column, index } = cursor;
    untrack(() => { refs.get(`${column}:${index}`)?.focus(); });
  });

  /** Stage one option and move the cursor onto it. */
  const pick = (column, option, index) => {
    cursor = { column, index };
    const next = [...picked];
    next[column] = option;
    onPick(next.join(':'));
  };

  /** Move inside one column, move between columns, or stage the option the keyboard is on. */
  const onOptionKeyDown = (event, column, index, option, count) => {
    if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      pick(column, option, index);
      return;
    }
    if (event.key === 'ArrowLeft' || event.key === 'ArrowRight') {
      event.preventDefault();
      const next = columns[column + (event.key === 'ArrowRight' ? 1 : -1)];
      if (next === undefined) return;
      // Columns hold different counts, so the row carried across stays inside the target column.
      const target = columns.indexOf(next);
      cursor = { column: target, index: Math.min(index, next.options.length - 1) };
      return;
    }
    if (event.key === 'Home' || event.key === 'End') {
      event.preventDefault();
      cursor = { column, index: event.key === 'Home' ? 0 : count - 1 };
      return;
    }
    if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp') return;
    event.preventDefault();
    const step = event.key === 'ArrowDown' ? 1 : -1;
    cursor = { column, index: Math.min(Math.max(index + step, 0), count - 1) };
  };

  /** Keep one option element under its column and index while it is mounted. */
  const register = key => (node) => {
    refs.set(key, node);
    return () => { if (refs.get(key) === node) refs.delete(key); };
  };
</script>
<PickerPopover {open} {anchorRef} {anchorName} label={t('timing.time')} className={css.clock} {onClose}>
  {#each columns as column, at (column.label)}<div role="listbox" aria-label={t(column.label)} class={css.column}>{#each column.options as option, index (option)}<div {@attach register(`${at}:${index}`)} role="option" aria-selected={option === picked[at]} tabindex={(cursor.column === at ? cursor.index : columnIndices[at]) === index ? 0 : -1} class={clsx(css.option, option === picked[at] && css.selected)} onclick={() => { pick(at, option, index); }} onkeydown={(event) => { onOptionKeyDown(event, at, index, option, column.options.length); }}><span class={css.optionLabel}>{option}</span></div>{/each}</div>{/each}
</PickerPopover>
