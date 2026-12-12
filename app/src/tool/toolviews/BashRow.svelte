<!-- Port of BashRow (packages/client/ui-tool/src/client/tool/toolviews/bash-sample.tsx:29-158): expandable Bash output
     with an accessible lifecycle label. While the call is preparing the row shows the description streamed so far and
     cannot expand. Props: the toolview owner, the Session scope (`sessionId`, root `useSessions`) and the locale seat. -->
<script module>
  /** Visually hidden status for the color-only running sweep and error tone. */
  function stateStatus(state, t) {
    switch (state) {
      case 'preparing': return t('row.preparing');
      case 'running': return t('bash.running');
      case 'error': return t('bash.failed');
      case 'stopped': return t('bash.stopped');
      default: return null;
    }
  }
</script>
<script>
  import {untrack} from 'svelte';
  import clsx from 'clsx';
  import CommandText from '../../primitives/CommandText.svelte';
  import InspectButton from '../../primitives/InspectButton.svelte';
  import TerminalBlock from '../../primitives/TerminalBlock.svelte';
  import TextShimmer from '../../primitives/TextShimmer.svelte';
  import {IconApiOutlineRegular, IconChevronDownOutlineRegular, IconChevronUpOutlineRegular}
    from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import {
    isBackgroundShellCall, isSettledPersistentShellCall, isSpilledShellCall, localizeTerminalCardModel, terminalBlockLabels, terminalCardModel,
    terminalFailed, terminalExitLabel,
  } from '../../client-modules/packages/client/ui-tool/src/client/tool/models/terminal-card-model.js';
  import {formatToolBody, toolRowModel} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/tool-call-model.js';
  import ExitCodeBadge from '../components/ExitCodeBadge.svelte';
  import css from '../../ported/packages/client/ui-tool/src/client/tool/toolviews/bash-sample.module.css';
  let {toolName, block, sessionId, useSessions, inspect, useDisclosure, t} = $props();
  const model = $derived(toolRowModel(toolName, block));
  // An omitted shell workdir is the session workspace; relative values resolve against it before reaching the
  // terminal primitive.
  const cwd = $derived(useSessions(list => list.byId[sessionId]?.cwd));
  const terminalModel = $derived(terminalCardModel(block, cwd));
  const terminal = $derived(terminalModel === null ? null : localizeTerminalCardModel(terminalModel, t));
  const labels = $derived(terminalBlockLabels(t));
  // Exit failures are result data even when the tool call itself succeeds.
  const state = $derived(model.state === 'ok' && terminalModel !== null && terminalFailed(terminalModel) ? 'error' : model.state);
  const status = $derived(stateStatus(state, t));
  const disclosure = untrack(() => useDisclosure());
  const toggleExpand = () => disclosure.toggle();
  const background = $derived(isBackgroundShellCall(block));
  // Failed or interrupted background launches retain raw input/output, as do other execution failures, persistent
  // results, and spill previews.
  const genericBody = $derived(terminal === null
    && (model.state === 'error' || isSettledPersistentShellCall(block) || isSpilledShellCall(block) || background)
    && (model.bodyRaw !== null || model.output !== null));
  const expandable = $derived(terminal !== null || genericBody);
  const open = $derived(disclosure.expanded && expandable);
  const body = $derived(open && genericBody && model.bodyRaw !== null ? formatToolBody(model.variant, model.bodyRaw) : null);
  const normalSummary = $derived(terminal?.description ?? model.summary);
  const exitLabel = $derived(terminalExitLabel(terminalModel, t));
  const settlementLine = $derived(exitLabel !== null ? null : state === 'error'
    ? model.errorSummary ?? normalSummary
    : state === 'stopped' ? t('bash.stopped') : null);
  const running = $derived(state === 'running' || state === 'preparing');
  const toggleFromKeyboard = event => {
    if (!expandable || (event.key !== 'Enter' && event.key !== ' ')) return;
    event.preventDefault();
    toggleExpand();
  };
</script>
{#snippet header()}<TextShimmer className={css.title} children={t(model.titleKey)} /><span class={css.sep} data-shimmer-decoration="true"
  aria-hidden="true"></span><span class={clsx(css.summary, exitLabel === null && state === 'error' && css.errorSummary,
  exitLabel === null && state === 'stopped' && css.stoppedSummary)}><TextShimmer children={settlementLine ?? normalSummary} /></span>{#if exitLabel !== null}<ExitCodeBadge
  label={exitLabel} />{/if}{/snippet}
<div class={css.card} data-inspect-scope="true"><!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_static_element_interactions --><div
  class={css.root} data-sample="bash" data-variant="bash" data-state={state} data-expandable={expandable || undefined}
  role={expandable ? 'button' : undefined} tabindex={expandable ? 0 : undefined} aria-expanded={expandable ? open : undefined}
  onclick={expandable ? toggleExpand : undefined} onkeydown={expandable ? toggleFromKeyboard : undefined}><span class={css.leading}>{#if open}<IconChevronUpOutlineRegular
  className={css.chevron} />{:else if expandable}<span class={css.iconIdle}><IconApiOutlineRegular size={14} /></span><IconChevronDownOutlineRegular
  className={clsx(css.chevron, css.chevronHover)} />{:else}<IconApiOutlineRegular size={14} />{/if}</span>{#if status !== null}<span
  class={css.visuallyHidden}>{status}</span>{/if}<TextShimmer active={running} children={header} /></div>{#if open}<div class={css.bodyWrap}>{#if terminal !== null}<TerminalBlock
  {...terminal.card} maxLines={Infinity} {labels} className={css.terminal} />{:else}<div class={css.ioCard}>{#if body !== null}<div class={css.ioSection}><span
  class={css.ioLabel}>{t('row.input')}</span>{#if background}<CommandText className={css.commandInput} text={body} label={t('row.commandArguments')} />{:else}<span
  class={css.ioText}>{body}</span>{/if}</div>{/if}{#if body !== null && model.output !== null}<span class={css.ioDivider} aria-hidden="true"></span>{/if}{#if model.output !== null}<div
  class={css.ioSection}><span class={css.ioLabel}>{t('row.output')}</span><span class={css.ioText}
  data-error={state === 'error' || undefined}>{model.output}</span></div>{/if}</div>{/if}{#if inspect !== undefined}<InspectButton label={t('row.inspect')}
  onClick={inspect} />{/if}</div>{/if}</div>
