function humanBytes(bytes) {
    if (bytes >= 1024 * 1024)
        return `${Math.round(bytes / (1024 * 1024))} MB`;
    if (bytes >= 1024)
        return `${Math.round(bytes / 1024)} KB`;
    return `${bytes} B`;
}
export function failureLine(t, failure) {
    switch (failure.code) {
        case 'workspace-file/not-found': return t('error.notFound');
        case 'workspace-file/too-large':
            return t('error.tooLarge', { limit: humanBytes(failure.details.limit) });
        case 'workspace-file/not-text': return t('error.notText');
        case 'workspace-file/not-regular-file': return t('error.notRegularFile');
        default: return t('error.unavailable', { message: failure.message });
    }
}
export function emptyFailureRecourse(failure) {
    switch (failure.code) {
        case 'workspace-file/not-text':
        case 'workspace-file/too-large':
            return 'open';
        case 'workspace-file/not-found':
        case 'workspace-file/not-regular-file':
            return 'none';
        default: return 'retry';
    }
}
