<script>
// Port of Markdown (Markdown.tsx): saved detail text through the shared compact Markdown component.
import MarkdownText from '../../primitives/MarkdownText.svelte';
let { text, t } = $props();
const labels = $derived({
  code: {
    copyLabel: t('markdownCopy'),
    copiedLabel: t('markdownCopied'),
    toolbarLabels: { codeLabel: t('markdownCode'), wrapLabel: t('markdownWrap'), unwrapLabel: t('markdownUnwrap') },
  },
  footnotes: t('markdownFootnotes'),
});
</script>
<div class="timeline-markdown"><MarkdownText {text} {labels} variant="compact" /></div>
