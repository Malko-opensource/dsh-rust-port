<script module lang="ts">
/** Presentation selected by a reference renderer, independent of its matching grammar. */
export interface ReferenceChipProps {
  readonly appearance: string
  /** Explicit object-menu gesture bindings (React names: onContextMenu, onKeyDown, tabIndex); absent for display-only references. */
  readonly contextMenuProps?: { onContextMenu?: (event: MouseEvent) => void; onKeyDown?: (event: KeyboardEvent) => void; tabIndex?: number } | undefined
  readonly label: string
  readonly title: string
  /** Absent for display-only references and previews. */
  readonly onActivate?: (() => void) | undefined
}
</script>
<script lang="ts">
import clsx from 'clsx';
import css from "../ported/packages/client/ui-primitives/src/client/user-text.module.css";
import markdownCss from "../ported/packages/client/ui-primitives/src/client/markdown/MarkdownText.module.css";
import { ReferenceIconRegular } from "../projected-ui/packages/client/ui-primitives/src/client/ReferenceIcon/index.js";
import { nativeControlProps, primaryClick } from "./control-dom.js";
/** Render a reference label, or a keyboard-accessible button when activation is supplied. */
let { appearance, label, title, onActivate, contextMenuProps } = $props();
let slash = $derived(appearance === 'skill' || appearance === 'command');
let className = $derived(clsx(css.refChip, slash && css.slashChip));
let gestures = $derived(nativeControlProps(contextMenuProps ?? {}));
function activate(event) {
  // Text selection and repeated pointer clicks do not activate the reference.
  if (event.detail > 1 || (event.detail !== 0 && event.currentTarget.ownerDocument.getSelection()?.isCollapsed === false)) return;
  onActivate();
}
</script>
{#snippet contents()}{#if !slash}<ReferenceIconRegular kind={appearance} size={16} className={css.refIcon} />{/if}{label}{/snippet}
{#if onActivate === undefined}<span {...gestures} class={className} data-ref-chip={appearance} {title}>{@render contents()}</span>{:else}<button type="button" {...gestures} class={clsx(className, markdownCss.fileMention)} data-ref-chip={appearance} {title} onclick={primaryClick(activate)}>{@render contents()}</button>{/if}
