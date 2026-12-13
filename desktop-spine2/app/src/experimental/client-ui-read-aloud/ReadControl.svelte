<!-- Port of client-ui-read-aloud/src/client/ReadControl.tsx: the speaker control shared by the reply action row and the
     voice preference: a speaker while idle, four pulsing bars from the click until sound, a moving waveform while
     audio plays. The label of its next action is the tooltip and accessible name. -->
<script>
  import Tooltip from '../../primitives/Tooltip.svelte';
  import { IconSpeakerOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../../ported/packages/experimental/client-ui-read-aloud/src/client/ReadAloud.module.css';
  const BARS = { loading: [0, 1, 2, 3], playing: [0, 1, 2, 3, 4] };
  let { phase, idleLabel, busyLabel, disabled, onToggle } = $props();
  const label = $derived(phase === undefined ? idleLabel : busyLabel);
</script>
<Tooltip {label} side="bottom">{#snippet children(attach, events)}<button use:attach {...events({ onclick: onToggle })} type="button" class={css.action} aria-label={label} data-read-aloud={phase ?? 'idle'}
  data-action-ongoing={phase === undefined ? undefined : ''} {disabled}>{#if phase === undefined}<IconSpeakerOutlineRegular />{:else}<span class={css[phase]} aria-hidden="true">{#each BARS[phase] as bar (bar)}<i></i>{/each}</span>{/if}</button>{/snippet}</Tooltip>
