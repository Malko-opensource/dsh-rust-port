<script>
import MarkdownText from "../markdown/Markdown.svelte";
import css from "../ported/packages/client/ui-sidebar-documentpreview/src/client/TextPreview.module.css";
import markdown from "../ported/packages/client/ui-sidebar-documentpreview/src/client/markdown/MarkdownBody.module.css";
let { useTabInfo, t } = $props();
let params = $derived(useTabInfo().tab.navigation.params);
let text = $derived(params && 'summaryMarkdown' in params ? params.summaryMarkdown : undefined);

</script>

<section class={css.body} aria-label={t('summary.title')} data-compaction-preview={true}>{#if text === undefined}<p class={css.statusLine} role={"status"}>{t('summary.expired')}</p>{:else}<div class={markdown.document} data-document-markdown={true}><MarkdownText text={text} labels={{
                    code: { copyLabel: t('code.copy'), copiedLabel: t('code.copied'), toolbarLabels: {
                            codeLabel: t('codeBlock.title'), wrapLabel: t('codeBlock.wrap'), unwrapLabel: t('codeBlock.unwrap'),
                        } }, footnotes: t('footnotes'),
                }}></MarkdownText></div>{/if}</section>
