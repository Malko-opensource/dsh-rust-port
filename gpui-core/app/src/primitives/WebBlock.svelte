<script module lang="ts">
export interface WebSourceView {
  url: string
  title?: string | undefined
  snippet?: string | undefined
  publishedAt?: string | undefined
}
export interface WebBlockLabels {
  noResults: string
  sourcesTruncated: string
  http: string
  contentTruncated: string
  /** MarkdownLabels of the markdown answer. */
  markdown: unknown
}
export interface WebSearchBlockProps {
  kind: 'search'
  labels: WebBlockLabels
  answer?: string | undefined
  sources: WebSourceView[]
  truncated: boolean
  className?: string | undefined
}
export interface WebFetchBlockProps {
  kind: 'fetch'
  labels: WebBlockLabels
  url: string
  statusCode: number
  truncated: boolean
  className?: string | undefined
}
export type WebBlockProps = WebSearchBlockProps | WebFetchBlockProps

/** Only http(s) becomes an href; anything else renders as plain text. */
function safeHref(url: string): string | undefined {
  try {
    const { protocol } = new URL(url)
    return protocol === 'http:' || protocol === 'https:' ? url : undefined
  } catch {
    return undefined
  }
}

function linkLabel(url: string, title: string | undefined): string {
  if (title !== undefined && title !== '') return title
  try {
    const { hostname } = new URL(url)
    return hostname === '' ? url : hostname
  } catch {
    return url
  }
}
</script>
<script lang="ts">
// Port of packages/client/ui-primitives/src/client/WebBlock.tsx (pinned 841f76d). The answer renders through the
// ported MarkdownText (app/src/markdown/Markdown.svelte) and the link glyph through the generated LinkIconMedium.
import clsx from 'clsx';
import css from "../ported/packages/client/ui-primitives/src/client/WebBlock.module.css";
import Markdown from "../markdown/Markdown.svelte";
import { element } from "../markdown/elements.svelte.js";
import { LinkIconMedium } from "../markdown/generated/LinkIcon.js";
import { svgMarkup } from './svg-markup.js';
let props = $props();
let empty = $derived(props.kind === 'search' && (props.answer === undefined || props.answer === '') && props.sources.length === 0);
</script>
{#snippet safeLink(url, label, className)}{@const href = safeHref(url)}{#if href === undefined}<span class={className}>{label}</span>{:else}<a class={className} {href} target="_blank" rel="noopener noreferrer">{@html svgMarkup(element(LinkIconMedium, { kind: 'url', href, className: css.linkIcon }))}{label}</a>{/if}{/snippet}
{#if props.kind === 'search'}<div class={clsx(css.block, props.className)} data-web="search">{#if props.answer !== undefined && props.answer !== ''}<div class={css.answer}><Markdown text={props.answer} labels={props.labels.markdown} /></div>{/if}{#if empty}<div class={css.empty}>{props.labels.noResults}</div>{:else}<ol class={css.sources}>{#each props.sources as source, index}<li class={css.source} value={index + 1}>{@render safeLink(source.url, linkLabel(source.url, source.title), css.sourceLink)}{#if source.snippet !== undefined && source.snippet !== ''}<div class={css.snippet}>{source.snippet}</div>{/if}{#if source.publishedAt !== undefined && source.publishedAt !== ''}<div class={css.published}>{source.publishedAt}</div>{/if}</li>{/each}</ol>{/if}{#if props.truncated}<div class={css.truncated}>{props.labels.sourcesTruncated}</div>{/if}</div>{:else}<div class={clsx(css.block, css.fetch, props.className)} data-web="fetch">{@render safeLink(props.url, props.url, css.fetchUrl)}<div class={css.fetchMeta}><span class={css.status}>{props.labels.http} {props.statusCode}</span>{#if props.truncated}<span class={css.truncated}>{props.labels.contentTruncated}</span>{/if}</div></div>{/if}
