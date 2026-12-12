<!--
  Parity probe: the Svelte Tooltip takes an anchor snippet (attach, anchorEvents) where React clones one child element.
  anchor 'button': a DOM anchor (use:attach). 'wrapper': a span anchor around a focusable button (focus bubbles as
  focusin). 'Button' / 'MarqueeText': a component anchor, which takes attach={attach} (components reject use: directives); its own
  onClick and ref are kept and run with the tooltip's.
-->
<script>
import Tooltip from '../../app/src/primitives/Tooltip.svelte';
import Button from '../../app/src/primitives/Button.svelte';
import MarqueeText from '../../app/src/primitives/MarqueeText.svelte';
let { anchorText = 'anchor', anchor = 'button', onAnchorClick, onAnchorClickCapture, anchorRef, ...props } = $props();
</script>
<Tooltip {...props}>{#snippet children(attach, events)}{#if anchor === 'MarqueeText'}<MarqueeText attach={attach} ref={anchorRef} className="envName" tabIndex={0} {...events({})}>{anchorText}</MarqueeText>{:else if anchor === 'Button'}<Button attach={attach} ref={anchorRef} {...events({ onClick: onAnchorClick })}>{anchorText}</Button>{:else if anchor === 'wrapper'}<span use:attach {...events({})}><button type="button">{anchorText}</button></span>{:else}<button type="button" use:attach {...events({ onclick: onAnchorClick, onClickCapture: onAnchorClickCapture })}>{anchorText}</button>{/if}{/snippet}</Tooltip>
