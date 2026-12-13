export function lightboxLabels(t) {
    return { dialog: t('image.preview'), close: t('image.closePreview') };
}
export function messageImageLabels(t) {
    return {
        image: t('image.label'),
        open: t('image.openOriginal'),
        openNamed: label => t('image.openOriginalLabel', { label }),
        loading: t('image.loading'),
        loadFailed: t('image.loadFailed'),
        lightbox: lightboxLabels(t),
    };
}
export function dropOverlayLabels(t, accepting, limits) {
    if (!accepting)
        return { title: t('attachment.dropBlocked') };
    return {
        title: t('attachment.dropTitle'),
        desc: limits === undefined ? undefined : t('attachment.dropDesc', limits),
    };
}
export function fileCardLabels(t, name) {
    return {
        label: t('file.pending'),
        remove: t('file.remove', { name }),
        uploading: t('file.uploading'),
        failed: t('file.uploadFailed'),
        retry: t('file.retry', { name }),
    };
}
export function attachmentRailLabels(t) {
    return {
        group: t('attachment.pending'),
        scrollLeft: t('attachment.scrollLeft'),
        scrollRight: t('attachment.scrollRight'),
    };
}
