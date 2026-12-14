<!-- Parity probe: MarkdownText inside a MarkdownDelegateProvider whose renderCode snippet renders custom fences. -->
<script>
import MarkdownDelegateProvider from '../../app/src/primitives/MarkdownDelegateProvider.svelte';
import MarkdownText from '../../app/src/primitives/MarkdownText.svelte';
let { renderCode, ...props } = $props();
</script>
<MarkdownDelegateProvider {renderCode}>{#snippet children()}<MarkdownText {...props} />{/snippet}</MarkdownDelegateProvider>
