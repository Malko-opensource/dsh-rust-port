<!-- Port of SecretText (packages/client/ui-secret-mask/src/client/SecretText.tsx @ 841f76d): masked credential
     presentation with a per-value reveal control in interactive text. The keyed `conversation.user.text.node` renderer
     'secret'. Every mount, and every different original value at the same position, starts masked. -->
<script module>
  import {MASK} from '../ported/packages/client/ui-secret-mask/src/client/credential-masks.ts';

  const EYE_CONTOUR = 'M1.5 8C2.9 5.25 5.25 3.5 8 3.5C10.75 3.5 13.1 5.25 14.5 8C13.1 10.75 10.75 12.5 8 12.5C5.25 12.5 2.9 10.75 1.5 8Z';
  const EYE_PATH = `${EYE_CONTOUR}M10 8C10 9.1 9.1 10 8 10C6.9 10 6 9.1 6 8C6 6.9 6.9 6 8 6C9.1 6 10 6.9 10 8Z`;
  /** The struck-through glyph drops the pupil so it stays distinct at text size. */
  const EYE_OFF_PATH = `${EYE_CONTOUR}M2.5 2.5L13.5 13.5`;
  const MASK_RUNS = new RegExp(`(\\${MASK}+)`, 'u');

  /**
   * Split the masked form into kept text and mask runs (SecretText.tsx:28-37). Mask runs keep their characters for
   * copying and assistive technology but draw centered marks, because a font's own asterisk sits near the cap height.
   * Empty parts draw nothing.
   */
  function maskedParts(masked) {
    let offset = 0;
    const parts = [];
    for (const part of masked.split(MASK_RUNS)) {
      const key = offset;
      offset += part.length;
      if (part !== '') parts.push({key, part, mask:part.startsWith(MASK)});
    }
    return parts;
  }
</script>

<script>
  import css from '../ported/packages/client/ui-secret-mask/src/client/SecretText.module.css';

  let {node, raw, interactive, t} = $props();
  // Holding the revealed value instead of a flag re-masks a different credential that reuses this element.
  let revealedRaw = $state(undefined);
  const revealed = $derived(interactive && revealedRaw === raw);
</script>

{#snippet eyeGlyph(path)}<svg class={css.icon} viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width={1.3}
  stroke-linecap="round" aria-hidden="true"><path d={path} /></svg>{/snippet}
<span class={css.secret} data-secret=""><span class={css.value}>{#if revealed}{raw}{:else}{#each maskedParts(node.data.masked)
  as {key, part, mask} (key)}{#if mask}<span class={css.mask}>{part}</span>{:else}<span>{part}</span>{/if}{/each}{/if}</span
  >{#if interactive}<button type="button" class={css.toggle} aria-pressed={revealed} aria-label={t(revealed ? 'secret.hide' : 'secret.reveal')}
    onclick={() => { revealedRaw = revealed ? undefined : raw; }}>{@render eyeGlyph(revealed ? EYE_OFF_PATH : EYE_PATH)}</button>{/if}</span>
