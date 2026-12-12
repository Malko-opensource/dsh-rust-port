<script>
import {attachmentRailLabels,dropOverlayLabels,fileCardLabels,lightboxLabels} from "./labels.js";
import {installDocumentDropEvents} from "./drop-events.js";
import {untrack} from "svelte";
import {popupRef} from "../primitives/popup-dom.svelte.js";
import DropOverlay from "./DropOverlay.svelte";
import AttachmentRail from "./AttachmentRail.svelte";
import FileCard from "./FileCard.svelte";
import Tooltip from "../primitives/Tooltip.svelte";
import {IconWarningOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {IconRefreshOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {IconCloseFillRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import ImageLightbox from "../primitives/ImageLightbox.svelte";
import {nativeControlProps} from "../primitives/control-dom.js";
import {primaryClick} from "../primitives/control-dom.js";
import css from "../ported/packages/client/ui-attachment/src/client/ComposerAttachments.module.css";
let { attachments, canAcceptDrop, onAddFiles, onRemoveAttachment, uploads, onRetryFile, uploadFailureText, dropLimits, t, readFileDrag, useDocumentPortal, }=$props();

let Portal = $derived(useDocumentPortal());
let preview = $state.raw(null);
function setPreview(next) { preview = typeof next==="function" ? next(preview) : next; }
let dragActive = $state.raw(false);
function setDragActive(next) { dragActive = typeof next==="function" ? next(dragActive) : next; }
const dragDepth = popupRef(0);
const closePreview = () => { setPreview(null); };
let hookInput0 = $derived(attachments);
let hookInput1 = $derived(preview);
$effect(() => { void hookInput0; void hookInput1; return untrack(() => {
        if (preview !== null && !attachments.some(attachment => attachment.id === preview.id))
            setPreview(null);
    }); });
let hookInput2 = $derived(canAcceptDrop);
let hookInput3 = $derived(onAddFiles);
let hookInput4 = $derived(readFileDrag);
$effect(() => { void hookInput2; void hookInput3; void hookInput4; return untrack(() => {
        return installDocumentDropEvents(canAcceptDrop, onAddFiles, dragDepth, setDragActive, readFileDrag);
    }); });
let railItems = $derived.by(() => attachments.map(attachment => ({
        id: attachment.id,
        attachment,
    })));
</script>
{#if dragActive}<DropOverlay Portal={Portal} disabled={!canAcceptDrop} labels={dropOverlayLabels(t, canAcceptDrop, dropLimits)}></DropOverlay>{/if}{#if railItems.length > 0}<div class={css.rail}><AttachmentRail items={railItems} labels={attachmentRailLabels(t)}>{#snippet renderItem(item)}{@const attachment = item.attachment}{#if attachment.kind === 'file'}{@const upload = uploads[attachment.id]}<FileCard name={attachment.file.name || t('file.label')} bytes={attachment.file.size} state={upload === undefined || upload.status === 'uploading'
                            ? 'uploading'
                            : upload.status === 'ready' ? 'ready' : 'error'} {...upload?.status === 'uploading' && upload.total !== undefined && upload.total > 0
                        ? { progress: upload.loaded / upload.total }
                        : {}} labels={fileCardLabels(t, attachment.file.name)} onRemove={() => { onRemoveAttachment(attachment.id); }} onRetry={() => { onRetryFile(attachment.id); }}></FileCard>{:else}{@const upload = uploads[attachment.id]}{@const name = attachment.file.name || t('image.pending')}{@const refusal = upload?.status === 'error' && upload.reason !== undefined
                    ? uploadFailureText(upload.reason)
                    : undefined}<div class={css.imageItem}>{#if refusal !== undefined}<Tooltip label={refusal} side={"top"} delayMs={300} portal={true} openOnClick={true}>{#snippet children(attach,anchorEvents)}<button type={"button"} class={`${css.thumbnail} ${css.thumbnailFailed} ${css.thumbnailRefused}`} aria-label={refusal} use:attach {...anchorEvents({})}><img src={attachment.previewUrl} alt={""} /><span class={css.failureGlyph} aria-hidden={true}><IconWarningOutlineRegular size={16}></IconWarningOutlineRegular></span></button>{/snippet}</Tooltip>{:else}{#if upload?.status === 'error'}<Tooltip label={t('file.uploadFailed')} side={"top"} delayMs={300} portal={true}>{#snippet children(attach,anchorEvents)}<button type={"button"} class={`${css.thumbnail} ${css.thumbnailFailed}`} aria-label={t('file.retry', { name })} use:attach {...anchorEvents({"onclick": primaryClick(() => { onRetryFile(attachment.id); })})}><img src={attachment.previewUrl} alt={""} /><span class={css.failureGlyph} aria-hidden={true}><IconRefreshOutlineRegular size={16}></IconRefreshOutlineRegular></span></button>{/snippet}</Tooltip>{:else}<button type={"button"} class={css.thumbnail} title={t('image.openOriginal')} aria-busy={upload?.status === 'uploading'} onclick={primaryClick(() => { setPreview(attachment); })}><img src={attachment.previewUrl} alt={name} /></button>{/if}{/if}{#if upload?.status === 'uploading'}<span class={css.progressTrack} aria-hidden={true}><span class={css.progressBar} style={nativeControlProps({style:upload.total === undefined || upload.total <= 0
                            ? undefined
                            : { width: `${String(Math.min(1, upload.loaded / upload.total) * 100)}%` }}).style}></span></span>{/if}<button type={"button"} class={css.remove} aria-label={t('image.remove', { name })} onclick={primaryClick(() => { onRemoveAttachment(attachment.id); })}><IconCloseFillRegular size={12}></IconCloseFillRegular></button></div>{/if}{/snippet}</AttachmentRail></div>{/if}{#if preview !== null}<ImageLightbox src={preview.previewUrl} alt={preview.file.name || t('image.original')} labels={lightboxLabels(t)} onClose={closePreview}></ImageLightbox>{/if}
