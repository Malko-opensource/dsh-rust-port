<!-- Port of the Node component in client-ui-claude-code-mods/src/client/Band.tsx: one serialized Claude Code node —
     text, a styled Text span, a Button that runs its action on the Host, or a Box. -->
<script>
  import css from '../../ported/packages/experimental/client-ui-claude-code-mods/src/client/Band.module.css';
  import { boxStyle, textAttributes } from './band-node.js';
  import BandNode from './BandNode.svelte';
  let { node, path, generation, pending, onPress, hotkeyLabel } = $props();
  const button = $derived.by(() => {
    if (typeof node === 'string' || node.type !== 'Button') return undefined;
    const hotkey = typeof node.props['hotkey'] === 'string' ? node.props['hotkey'] : undefined;
    // A Button without an action id has no onPress: drawn, never pressable.
    const actionId = node.actionId ?? '';
    return { label: String(node.props['label']), hotkey, actionId,
      disabled: node.props['disabled'] === true || actionId === '' || pending !== undefined };
  });
  const box = $derived(typeof node === 'string' || node.type === 'Text' || node.type === 'Button' ? undefined : boxStyle(node.props));
</script>
{#snippet children()}{#each node.children as child, index (`${path}.${index}`)}<BandNode node={child} path={`${path}.${index}`} {generation} {pending} {onPress} {hotkeyLabel} />{/each}{/snippet}
{#if typeof node === 'string'}{node}{:else if node.type === 'Text'}<span class={css.text} {...textAttributes(node.props)}>{@render children()}</span>{:else if button}<button type="button" class={css.button} disabled={button.disabled} aria-busy={String(pending === button.actionId)}
  onclick={() => { onPress(button.actionId); }}>{button.label}{#if button.hotkey !== undefined}<span class={css.hotkey}>{hotkeyLabel(button.hotkey)}</span>{/if}</button>{:else}<div class={css.box} style={box.style} {...box.attributes}>{@render children()}</div>{/if}
