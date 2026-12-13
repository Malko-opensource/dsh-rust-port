<!-- Port of TeamCommandRow (packages/client/ui-agent-team/src/client/TeamCommandRow.tsx @ 841f76d): the recorded Team
     command with the shared agent glyph and disclosure; recorded failures and multiline output remain expandable. -->
<script module>
  function commandSummary(node, t) {
    const outcome = node.outcome;
    if (outcome === null) return t('command.running');
    switch (outcome.kind) {
      case 'success':
        return outcome.text || t('command.done');
      case 'error': {
        const reason = outcome.text?.trim().split(/\r?\n/u)[0];
        return reason ? t('command.failedReason', { reason }) : t('command.failed');
      }
      default: throw new Error(`Unexpected value: ${String(outcome.kind)}`);
    }
  }
</script>
<script>
  import DisclosureRow from '../primitives/DisclosureRow.svelte';
  import TextShimmer from '../primitives/TextShimmer.svelte';
  import { IconUsersOutlineRegular } from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../ported/packages/client/ui-agent-team/src/client/TeamCommandRow.module.css';

  let { node, t } = $props();
  let expanded = $state(false);
  const running = $derived(node.outcome === null);
  const failed = $derived(node.outcome?.kind === 'error');
  const summary = $derived(commandSummary(node, t));
  const body = $derived(node.outcome?.text);
  const expandable = $derived(body !== undefined && body !== '' && (failed || body.includes('\n')));
</script>
{#snippet icon()}<IconUsersOutlineRegular size={14} />{/snippet}
{#snippet collapsedContent()}<span class={css.separator} data-shimmer-decoration="true" aria-hidden="true"></span><span class={css.summary}
  data-error={failed || undefined}><TextShimmer children={summary} /></span>{/snippet}
<div class={css.root} data-team-command="true" data-state={running ? 'running' : failed ? 'error' : 'ok'} aria-busy={running || undefined}><DisclosureRow
  {icon} title={t('command.title')} titleClassName={css.title} {running} open={expanded && expandable} {expandable} expandOnRowClick
  keepContentWhenOpen onToggle={() => { expanded = !expanded; }} {collapsedContent}><pre class={css.body} data-error={failed || undefined}>{body}</pre></DisclosureRow></div>
