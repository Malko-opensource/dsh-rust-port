<!-- Parity probe: a Modal owning an open Menu portaled to <body>. Keys pressed in the menu reach the Modal's
     onKeyDownCapture first (React delivers portal events through the owner tree). -->
<script>
import Modal from '../../app/src/primitives/Modal.svelte';
import Menu from '../../app/src/primitives/Menu.svelte';
let { menu, ...props } = $props();
</script>
<Modal {...props}>{#snippet children()}<Menu {...menu}>{#snippet anchor()}<button type="button">More</button>{/snippet}</Menu>{/snippet}</Modal>
