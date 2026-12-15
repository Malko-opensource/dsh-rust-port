<!-- The Session panel's details Factory as the original team-board spec renders it (team-board.client.spec.tsx:57-67):
     one element per part in order. ui-session-panel's own suite owns the real markup. -->
<script>
  let { title, lines = [], status, facts = [] } = $props();
</script>
<div data-session-panel-details="">{#if title !== undefined}<div>{title}</div>{/if}{#each lines as line (line)}<div>{line}</div>{/each}{#if status !== undefined}<div
  data-state={status.state}>{status.label}</div>{/if}{#if facts.length > 0}<div>{#each facts as fact (fact.kind)}<span data-fact={fact.kind}>{fact.label}</span>{/each}</div>{/if}</div>
