<!-- Port of TextForm in client-ui-forge/src/client/ReviewThreads.tsx: a plain-text field with Cancel and the actions that send it. -->
<script>
  import { textChange } from '../shared/text-change.js';
  import { untrack } from 'svelte';
  import clsx from 'clsx';
  import Button from '../../primitives/Button.svelte';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ReviewThreads.module.css';
  import composerCss from '../../ported/packages/experimental/client-ui-forge/src/client/ReviewComposer.module.css';
  // children(text, blank) draws the sending actions.
  let { label, initial, busy, error, cancel, children } = $props();
  let text = $state(untrack(() => initial));
  // React's autoFocus focuses the field once mounted without writing the attribute.
  const focusOnMount = (node) => { node.focus(); };
  // Reports as React's onChange does, on input and on a scripted change event alike.
  const textEdit = textChange((event) => { text = event.target.value; });
</script>
<div class={css.form}><textarea use:focusOnMount class={composerCss.input} rows={3} value={text} defaultValue={text} disabled={busy} aria-label={label} placeholder={label} {@attach textEdit}></textarea>{#if error !== null}<div class={composerCss.error} role="alert">{error}</div>{/if}<div class={css.formActions}><Button size="sm" className={clsx(composerCss.cancel)} disabled={busy} onClick={cancel.run}>{cancel.label}</Button>{@render children(text, text.trim() === '')}</div></div>
