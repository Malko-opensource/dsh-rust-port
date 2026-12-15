export function reviewPreviewAddress(sessionId, requestKey) {
    return `dsh-resource://plan-review/${encodeURIComponent(sessionId)}/${encodeURIComponent(requestKey)}`;
}
export function isReviewPreviewAddress(address) {
    return /^dsh-resource:\/\/plan-review\/[^/?#]+\/[^/?#]+$/.test(address);
}
