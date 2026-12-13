export function analyticsMode(id) {
    if (id === '')
        return undefined;
    switch (id) {
        case 'cordis': return 'creator';
        case 'ptc': return 'ptc';
        case 'minimal': return 'minimal';
        case 'standard': return 'standard';
        default: return 'other';
    }
}
