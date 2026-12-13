<!-- Port of client-ui-claude-code-mods/src/client/Band.tsx: the band above the prompt — the session's current mod
     drawing, with buttons that run their `onPress` on the Host. Hotkeys are shown as hints; a press is a click. -->
<script>
  import css from '../../ported/packages/experimental/client-ui-claude-code-mods/src/client/Band.module.css';
  import BandNode from './BandNode.svelte';
  let { press, useBand, t } = $props();
  const snapshot = $derived(useBand(value => value));
  let pending = $state(undefined);
  let notice = $state(undefined);
  const onPress = (actionId) => {
    const current = snapshot;
    pending = actionId;
    notice = undefined;
    press(current.generation, actionId).then(
      () => { pending = undefined; },
      (error) => {
        pending = undefined;
        notice = t('press.failed', { message: error instanceof Error ? error.message : String(error) });
      },
    );
  };
  const hotkeyLabel = hotkey => `[${hotkey}]`;
</script>
{#if !(snapshot === undefined || snapshot.tree === null)}<div class={css.band} role="group" aria-label={t('band')} data-generation={snapshot.generation}>{#each snapshot.tree as node, index (`${snapshot.generation}.${index}`)}<span class={css.text}><BandNode {node} path={String(index)} generation={snapshot.generation} {pending} {onPress} {hotkeyLabel} /></span>{/each}{#if notice !== undefined}<div class={css.notice} role="status">{notice}</div>{/if}</div>{/if}
