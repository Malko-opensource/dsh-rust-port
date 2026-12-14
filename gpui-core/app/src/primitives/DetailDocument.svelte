<script module lang="ts">
export { detailDocumentState } from '../projected-ui/packages/client/ui-primitives/src/client/DetailDocument/values.js';
export { useDetailDocumentLabels } from './detail-document-labels.svelte.js';
/** One read of a long Markdown description, such as a plugin's detail document. */
export type DetailDocumentState =
  | { readonly status: 'loading' }
  | { readonly status: 'found'; readonly markdown: string }
  | { readonly status: 'none' }
  | { readonly status: 'error'; readonly message: string }
/** A read as owners track it: in flight, settled with a document or none, or failed with a localized message. */
export type DetailDocumentRead =
  | undefined
  | { readonly status: 'loading' }
  | { readonly status: 'ready'; readonly markdown: string | undefined }
  | { readonly status: 'error'; readonly message: string }
/** Translated strings of a detail document's chrome, as an owner's dictionary supplies them. */
export interface DetailDocumentCopy {
  readonly title: string
  readonly loading: string
  readonly retry: string
  readonly copy: string
  readonly copied: string
  readonly codeBlock: string
  readonly wrap: string
  readonly unwrap: string
  readonly footnotes: string
}
/** Localized chrome of a detail document. */
export interface DetailDocumentLabels {
  readonly title: string
  readonly loading: string
  readonly retry: string
  readonly markdown: unknown
}
</script>
<script lang="ts">
import css from "../ported/packages/client/ui-primitives/src/client/DetailDocument.module.css";
import Markdown from '../markdown/Markdown.svelte';
import Button from './Button.svelte';
import StateDot from './StateDot.svelte';
let { state, labels, images, onRetry } = $props();
</script>
{#if state.status !== 'none'}<section class={css.section} data-detail-document="true">{#if state.status === 'found'}<!-- svelte-ignore a11y_no_noninteractive_tabindex --><div class={css.document} role="region" aria-label={labels.title} tabindex={0}><Markdown text={state.markdown} labels={labels.markdown} pathImages={images} omitHtml={true} /></div>{:else if state.status === 'error'}<div class={css.failure}><p class={css.error} role="alert"><StateDot state="error" />{state.message}</p><Button variant="outline" size="sm" onClick={onRetry} children={labels.retry} /></div>{:else if state.status === 'loading'}<div class={css.skeleton} role="status" aria-label={labels.loading} aria-busy="true"><span class={`${css.bar} ${css.long}`}></span><span class={`${css.bar} ${css.long}`}></span><span class={`${css.bar} ${css.short}`}></span></div>{/if}</section>{/if}
