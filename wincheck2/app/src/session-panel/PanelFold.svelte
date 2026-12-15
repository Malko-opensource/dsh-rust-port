<!-- Port of PanelFold (packages/client/ui-session-panel/src/client/PanelFold.tsx @ 841f76d): the fold control of a
     Session panel list, offered as the `conversation.session.panel.fold` Component Factory. A panel row whose body is
     the button: a chevron in the icon column, down while rows are held back and up once they all show, and the label. -->
<script>
  import { IconChevronDownOutlineRegular, IconChevronUpOutlineRegular } from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../ported/packages/client/ui-session-panel/src/client/SessionPanel.module.css';
  let { expanded, label, name, onToggle } = $props();
</script>
<div class={css.fold} data-session-panel-row="fold"><button type="button" data-row-part="body" aria-expanded={expanded} aria-label={name}
  onclick={onToggle}><span data-row-part="icon" aria-hidden="true">{#if expanded}<IconChevronUpOutlineRegular size={14} />{:else}<IconChevronDownOutlineRegular
  size={14} />{/if}</span><span data-row-part="content">{label}</span></button></div>
