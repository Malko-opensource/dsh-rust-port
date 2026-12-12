<script>
import {fileExtension} from "../ported/packages/client/ui-primitives/src/client/file-classification.js";
import {fileSizeText} from "../ported/packages/client/ui-primitives/src/client/file-size.ts";
import FileTypeIcon from "../primitives/FileTypeIcon.svelte";
import {IconCloseFillRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {nativeControlProps} from "../primitives/control-dom.js";
import {primaryClick} from "../primitives/control-dom.js";
import css from "../ported/packages/client/ui-attachment/src/FileCard.module.css";
let { name, bytes, state, progress, labels, onRemove, onRetry, }=$props();

let extension = $derived(fileExtension(name).toUpperCase().slice(0, 8));
let meta = $derived(state === 'uploading'
        ? labels.uploading
        : state === 'error'
            ? labels.failed
            : [extension, fileSizeText(bytes)].filter(part => part !== '').join(' '));
let retryable = $derived(state === 'error');
</script>
<div class={`${css.card}${retryable ? ` ${css.failed}` : ''}`} title={name}><span class={css.icon} aria-hidden={true}>{#if state === 'uploading'}<span class={css.spinner}></span>{:else}<FileTypeIcon path={name}></FileTypeIcon>{/if}</span>{#if retryable}<button type={"button"} class={`${css.body} ${css.retry}`} aria-label={labels.retry} onclick={primaryClick(onRetry)}><span class={css.name}>{name}</span><span class={`${css.meta} ${css.metaFailed}`}>{meta}</span></button>{:else}<span class={css.body} aria-label={labels.label}><span class={css.name}>{name}</span><span class={css.meta}>{meta}</span></span>{/if}<button type={"button"} class={retryable ? `${css.remove} ${css.removeFailed}` : css.remove} aria-label={labels.remove} onclick={primaryClick(onRemove)}><IconCloseFillRegular size={12}></IconCloseFillRegular></button>{#if state === 'uploading'}<span class={css.progressTrack} aria-hidden={true}><span class={css.progressBar} style={nativeControlProps({style:progress === undefined ? undefined : { width: `${String(Math.min(1, Math.max(0, progress)) * 100)}%` }}).style}></span></span>{/if}</div>
