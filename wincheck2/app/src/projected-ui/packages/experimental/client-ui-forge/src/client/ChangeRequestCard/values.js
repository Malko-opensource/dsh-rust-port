export const REVIEW = {
    'approved': 'change.review.approved',
    'changes-requested': 'change.review.changesRequested',
    'review-required': 'change.review.required',
    'none': 'change.review.none',
};

export function reviewOutcome(snapshot, t) {
    return {
        value: t(REVIEW[snapshot.reviewDecision]),
        tone: snapshot.reviewDecision === 'changes-requested' ? 'error' : snapshot.reviewDecision === 'approved' ? 'success' : undefined,
    };
}
