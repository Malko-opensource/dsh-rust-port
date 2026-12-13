<!-- Port of IssuesRow in client-ui-forge/src/client/ChangeRequestOverview.tsx: the issues the change request closes. -->
<script>
  import Tooltip from '../../primitives/Tooltip.svelte';
  import RowParts from './RowParts.svelte';
  import { issueLabel } from './overview.svelte.js';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/Forge.module.css';
  import overview from '../../ported/packages/experimental/client-ui-forge/src/client/ChangeRequestOverview.module.css';
  let { snapshot, openLink, t } = $props();
</script>
{#snippet issueGlyph()}<svg width={16} height={16} viewBox="0 0 16 16" fill="none" aria-hidden="true"><circle cx="8" cy="8" r="6" stroke="currentColor" stroke-width={1.3} /><circle cx="8" cy="8" r="1.5" fill="currentColor" /></svg>{/snippet}
{#snippet value()}{t('issues.label')}{' '}{#each snapshot.closingIssues as issue, index (issue.url)}{@const label = issueLabel(issue, snapshot)}<span>{#if index > 0}{t('issues.separator')}{/if}<Tooltip label={issue.title} side="top" delayMs={500}>{#snippet children(attach, events)}<a class={overview.issue} href={issue.url} target="_blank" rel="noreferrer" data-state={issue.state} aria-label={t('issues.aria', { label, title: issue.title })} use:attach {...events({ onclick: (event) => { event.preventDefault(); openLink(issue.url); } })}>{label}</a>{/snippet}</Tooltip></span>{/each}{#if snapshot.closingIssuesTruncated}{t('issues.more')}{/if}{/snippet}
{#if snapshot.closingIssues.length !== 0}<div class={css.row} data-forge-closing-issues=""><RowParts label={undefined} icon={issueGlyph} opens={false} {value} /></div>{/if}
