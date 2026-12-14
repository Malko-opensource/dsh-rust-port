<!-- Svelte render site for a MarkdownDelegateProvider renderCode snippet: renders it with the fence info. -->
<script>
let { snippet, fence } = $props();
</script>
{@render snippet(fence)}
