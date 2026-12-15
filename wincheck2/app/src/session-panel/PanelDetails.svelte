<!-- Port of PanelDetails (packages/client/ui-session-panel/src/client/PanelDetails.tsx @ 841f76d): the details of one
     Session panel row for its HoverCard, offered as the `conversation.session.panel.details` Component Factory: the
     title, secondary lines, the state after its dot, and the measures on one line, each after the 14px icon of its
     kind. Absent or empty parts render nothing. -->
<script>
  import StateDot from '../primitives/StateDot.svelte';
  import { IconClockOutlineRegular, IconDatabaseOutlineRegular } from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../ported/packages/client/ui-session-panel/src/client/PanelDetails.module.css';
  let { title, lines = [], status, facts = [] } = $props();
  const factIcons = { tokens: IconDatabaseOutlineRegular, duration: IconClockOutlineRegular };
</script>
<div class={css.details} data-session-panel-details="">{#if title !== undefined}<div class={css.title}>{title}</div>{/if}{#each lines as line, index (index)}<div
  class={css.line}>{line}</div>{/each}{#if status !== undefined}<div class={css.status}><StateDot state={status.state} /><span>{status.label}</span></div>{/if}{#if facts.length > 0}<div
  class={css.facts}>{#each facts as fact (fact.kind)}{@const Icon = factIcons[fact.kind]}<span class={css.fact} data-fact={fact.kind}><span class={css.factIcon}
  aria-hidden="true"><Icon /></span>{fact.label}</span>{/each}</div>{/if}</div>
