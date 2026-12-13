<script>
  import { primaryClick } from '../../../../../../primitives/control-dom.js';
  let { className, expanded, hidden, labels, onToggle } = $props();
</script>

<button type="button" class={className} aria-expanded={expanded} aria-label={expanded ? labels.collapseAria : labels.expandAria(hidden)} onclick={primaryClick(() => onToggle())}>{expanded ? labels.collapse : labels.expand(hidden)}</button>
