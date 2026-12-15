export function normalizeAutoReviewReason(reason) {
    if (reason === null)
        return null;
    const normalized = reason.trim().replace(/[\r\n\u2028\u2029]+/gu, ' ');
    return normalized === '' ? null : normalized;
}
export function localizeAutoReviewDenial(denial, t) {
    const reason = normalizeAutoReviewReason(denial.reason) ?? t('tool.autoReviewReasonFallback');
    return {
        summary: t('tool.autoReviewRejected'),
        output: t('tool.autoReviewNotExecuted', { reason }),
    };
}
