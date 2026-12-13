<script>
import CodeBlock from "./CodeBlock.svelte";
import {parseFileAddress} from "../ported/packages/util/workspace-path/src/index.ts";
import {languageForPath} from "../markdown/generated/code-language.js";
import css from "../ported/packages/client/ui-sidebar-documentpreview/src/client/code/CodeBody.module.css";
let { resourceAddress, content, wrap, scrollportRef, t } = $props();
let file = $derived(parseFileAddress(resourceAddress));
let language = $derived(languageForPath(file.path));
function invalidAddress(){throw new Error(`ui-sidebar-documentpreview: not a file address "${resourceAddress}"`);}
</script>

{#if content.kind !== 'text'}{:else}{#if file === undefined}{invalidAddress()}{:else}<div class={css.renderer} data-code-preview={true} data-wrap={wrap}><CodeBlock className={css.code} contentRef={scrollportRef} code={content.text} lang={language} streaming={!content.eof} wrap={wrap} lineNumbers={true} copyLabel={t('copy')} copiedLabel={t('copied')} toolbarLabels={{ codeLabel: t('codeBlock.title'), wrapLabel: t('codeBlock.wrap'), unwrapLabel: t('codeBlock.unwrap') }}></CodeBlock></div>{/if}{/if}
