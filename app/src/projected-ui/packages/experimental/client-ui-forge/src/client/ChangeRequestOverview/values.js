export function rerunnable(checks) {
    const running = new Set(checks.flatMap(check => check.state === 'pending' && check.rerun !== null ? [check.rerun] : []));
    return checks.some(check => check.state === 'failure' && check.rerun !== null && !running.has(check.rerun));
}

export function rerunOf(displayed, rerunChecks) {
    return displayed.state === 'open' && displayed.canRerunChecks && rerunnable(displayed.checks) ? rerunChecks : undefined;
}

export function reviewersToAskAgain(reviewers) {
    return reviewers.filter(reviewer => reviewer.kind !== 'bot' && !reviewer.requested && reviewer.verdict !== null);
}
