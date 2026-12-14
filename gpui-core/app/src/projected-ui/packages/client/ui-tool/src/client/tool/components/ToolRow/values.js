export function stateStatus(state, t) {
    switch (state) {
        case 'preparing': return t('row.preparing');
        case 'running': return t('row.running');
        case 'error': return t('row.failed');
        case 'stopped': return t('row.stopped');
        default: return null;
    }
}
