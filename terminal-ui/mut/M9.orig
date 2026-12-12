<!-- Port of TerminalScreen in packages/client/ui-sidebar-terminal/src/client/terminal.tsx @ 841f76d: one xterm.js emulator
     per mounted model. React's layout effects become $effect blocks in the same order; each reads only the values the
     original lists as dependencies and runs its body untracked, so it reruns when (and only when) one of them changes. -->
<script module>
  /**
   * xterm.js reports the person's input and terminal-protocol replies through the same data event, so input that
   * follows a person's gesture within this window counts as typed; IME commits arrive in a later task. Scrolling is
   * not a gesture: xterm turns the wheel into arrow keys on the alternate screen, and reading must not take over.
   */
  const TYPED_INPUT_WINDOW_MS = 250;
  const INPUT_GESTURES = ['keydown', 'beforeinput', 'paste', 'compositionend', 'drop', 'mousedown', 'touchstart'];
  /** Focus-in and focus-out reports (DECSET 1004) that xterm.js sends when a click focuses the screen. */
  const FOCUS_REPORTS = new Set(['\x1b[I', '\x1b[O']);
  /** Built-in terminal stack placed after the user's normalized list. */
  const TERMINAL_FONT_STACK = 'ui-monospace, SFMono-Regular, Menlo, Consolas, monospace';
  function terminalFontFamily(list) {
    return list === '' ? TERMINAL_FONT_STACK : `${list}, ${TERMINAL_FONT_STACK}`;
  }
  function fitScreen(xterm, fit, state, model) {
    const dimensions = fit.proposeDimensions();
    const environment = state.environment;
    if (dimensions === undefined || environment === undefined) return;
    const cols = Math.min(dimensions.cols, environment.maxCols);
    const rows = Math.min(dimensions.rows, environment.maxRows);
    if (cols < 2 || rows < 1) return;
    xterm.resize(cols, rows);
    model.resize(cols, rows);
  }
</script>
<script>
  import { untrack } from 'svelte';
  import { Terminal } from '@xterm/xterm';
  import { FitAddon } from '@xterm/addon-fit';
  import '@xterm/xterm/css/xterm.css';
  import css from '../ported/packages/client/ui-sidebar-terminal/src/client/terminal.module.css';
  import { TerminalTheme } from '../client-modules/packages/client/ui-sidebar-terminal/src/client/terminal-theme.js';
  import { observeTerminalCursor } from '../client-modules/packages/client/ui-sidebar-terminal/src/client/terminal-cursor.js';

  let props = $props();
  // Each prop read through a derived: a prop passed as an expression (visible={tab.visible}) is re-read whenever its
  // source changes, and an effect must rerun only when the value itself changes, as React compares its dependencies.
  const state = $derived(props.state), model = $derived(props.model), visible = $derived(props.visible);
  const label = $derived(props.label), theme = $derived(props.theme);
  let element;
  let terminal, fit, colors;
  let lastRevision = 0;
  const fontFamily = $derived(terminalFontFamily(theme.fontFamilies.terminal));
  const fontSize = $derived(theme.fontSizes.terminal);
  // React's `current` ref: the latest render's values, read by callbacks outside any effect.
  const current = { get state() { return state; }, get visible() { return visible; }, get fontFamily() { return fontFamily; }, get fontSize() { return fontSize; } };
  const render = $derived(state.render);
  const writable = $derived(state.writable);
  const cols = $derived(state.info?.cols);
  const rows = $derived(state.info?.rows);

  // [model]: the emulator, its input gestures, data listener and size observer.
  $effect(() => {
    const owner = model;
    return untrack(() => {
      const node = element;
      const xterm = new Terminal({
        minimumContrastRatio: 4.5, cursorBlink: true, fontSize: current.fontSize, fontFamily: current.fontFamily,
        scrollback: current.state.environment?.scrollback ?? 0,
      });
      const addon = new FitAddon();
      xterm.loadAddon(addon);
      xterm.open(node);
      const palette = new TerminalTheme(xterm);
      colors = palette;
      const cursor = observeTerminalCursor(xterm, node, () => palette.cursor);
      xterm.textarea?.setAttribute('aria-label', label);
      terminal = xterm;
      fit = addon;
      lastRevision = 0;
      let gestureAt = Number.NEGATIVE_INFINITY;
      const gesture = () => { gestureAt = performance.now(); };
      for (const type of INPUT_GESTURES) node.addEventListener(type, gesture, { capture: true, passive: true });
      const input = xterm.onData((data) => {
        owner.write(data, performance.now() - gestureAt < TYPED_INPUT_WINDOW_MS && !FOCUS_REPORTS.has(data));
      });
      const measure = () => {
        if (!current.visible || !current.state.writable || node.clientWidth === 0 || node.clientHeight === 0) return;
        fitScreen(xterm, addon, current.state, owner);
      };
      const observer = new ResizeObserver(measure);
      observer.observe(node);
      return () => {
        observer.disconnect();
        for (const type of INPUT_GESTURES) node.removeEventListener(type, gesture, { capture: true });
        input.dispose();
        cursor.dispose();
        palette.dispose();
        xterm.dispose();
        terminal = undefined;
        fit = undefined;
      };
    });
  });

  // [theme, model]: screen colors from the themed element.
  $effect(() => {
    void theme; void model;
    untrack(() => {
      const style = getComputedStyle(element);
      colors.update(style.backgroundColor, style.color);
    });
  });

  // [fontFamily, fontSize, model]: xterm remeasures cells on option change; refit so the Host grid follows the new cell size.
  $effect(() => {
    const family = fontFamily, size = fontSize, owner = model;
    untrack(() => {
      const xterm = terminal;
      if (xterm.options.fontFamily === family && xterm.options.fontSize === size) return;
      xterm.options.fontFamily = family;
      xterm.options.fontSize = size;
      const { state: live, visible: shown } = current;
      if (shown && live.writable && element.clientWidth && element.clientHeight) fitScreen(xterm, fit, live, owner);
    });
  });

  // [state.render, model]: write each screen frame once, acknowledging it after xterm parses it.
  $effect(() => {
    const frame = render, owner = model;
    untrack(() => {
      const xterm = terminal;
      if (frame === undefined || frame.revision <= lastRevision) return;
      lastRevision = frame.revision;
      if (frame.frame.type === 'snapshot') {
        xterm.reset();
        xterm.resize(frame.frame.info.cols, frame.frame.info.rows);
      }
      xterm.write(frame.frame.type === 'snapshot' ? frame.frame.screen : frame.frame.data, () => { owner.acknowledge(frame.revision); });
    });
  });

  // [visible, state.writable, state.info?.cols, state.info?.rows, model]: input gate and grid size.
  $effect(() => {
    const shown = visible, canWrite = writable, owner = model;
    void cols; void rows;
    untrack(() => {
      const xterm = terminal;
      xterm.options.disableStdin = !canWrite;
      if (shown && canWrite && element?.clientWidth && element.clientHeight) fitScreen(xterm, fit, state, owner);
      else if (state.info !== undefined && !canWrite) xterm.resize(state.info.cols, state.info.rows);
    });
  });

  // [label]
  $effect(() => {
    const text = label;
    untrack(() => { terminal.textarea?.setAttribute('aria-label', text); });
  });
  // [visible, state.writable]
  $effect(() => {
    const shown = visible, canWrite = writable;
    untrack(() => { if (shown && canWrite) terminal.focus(); });
  });
</script>

<div class={css.screen} bind:this={element}></div>
