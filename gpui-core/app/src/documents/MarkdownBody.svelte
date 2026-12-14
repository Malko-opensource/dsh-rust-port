<script>
import FrontmatterBox from "./FrontmatterBox.svelte";
import MarkdownText from "../markdown/Markdown.svelte";
import {splitFrontmatter} from "../ported/packages/client/ui-sidebar-documentpreview/src/client/markdown/frontmatter.ts";
import {markdownImageUrl} from "../ported/packages/client/ui-sidebar-documentpreview/src/client/markdown/path-images.ts";
import css from "../ported/packages/client/ui-sidebar-documentpreview/src/client/markdown/MarkdownBody.module.css";
import {untrack} from "svelte";
let { content, resourceAddress, useResource, t } = $props();
let absolutePath = $derived(useResource(resourceAddress).value?.absolutePath);
let pathImages = $derived.by(() => { void (absolutePath); return untrack(() => (((absolutePath) => () => ({
        resolve: value => markdownImageUrl(document.baseURI, absolutePath, value),
    }))(absolutePath))()); });
let copyLabel = $derived(t('code.copy'));
let copiedLabel = $derived(t('code.copied'));
let footnotes = $derived(t('footnotes'));
let codeLabel = $derived(t('codeBlock.title'));
let wrapLabel = $derived(t('codeBlock.wrap'));
let unwrapLabel = $derived(t('codeBlock.unwrap'));
let labels = $derived.by(() => { void (copyLabel); void (copiedLabel); void (footnotes); void (codeLabel); void (wrapLabel); void (unwrapLabel); return untrack(() => (((copyLabel, copiedLabel, codeLabel, wrapLabel, unwrapLabel, footnotes) => () => ({
        code: { copyLabel, copiedLabel, toolbarLabels: { codeLabel, wrapLabel, unwrapLabel } }, footnotes,
    }))(copyLabel, copiedLabel, codeLabel, wrapLabel, unwrapLabel, footnotes))()); });
let text = $derived(content.kind === 'text' ? content.text : '');
let split = $derived.by(() => { void (text); return untrack(() => (((text) => () => splitFrontmatter(text))(text))()); });

</script>

{#if content.kind !== 'text'}{:else}<div class={css.document} data-document-markdown={true}>{#if split === undefined}{:else}<FrontmatterBox source={split.source}></FrontmatterBox>{/if}<MarkdownText text={split?.body ?? text} streaming={!content.eof} labels={labels} pathImages={pathImages}></MarkdownText></div>{/if}
