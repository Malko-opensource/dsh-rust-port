export function planFailureLine(t, failure) {
    switch (failure.code) {
        case 'plan/invalid-address': return t('preview.invalidAddress');
        case 'plan/not-found': return t('preview.notFound');
        default: return failure.message;
    }
}
