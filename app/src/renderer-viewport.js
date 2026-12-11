import {bindSnapshotSelector} from './sidebar-snapshot.js';
const wholeViewport = (viewport) => viewport;
export function bindDocumentViewport(page) {
    const useSelection = bindSnapshotSelector(documentViewport(page));
    return function useDocumentViewport() { return useSelection(wholeViewport); };
}
export function documentViewport(page) {
    let snapshot;
    return {
        getSnapshot() {
            const { clientWidth: width, clientHeight: height } = page.documentElement;
            if (snapshot?.width !== width || snapshot.height !== height)
                snapshot = { width, height };
            return snapshot;
        },
        subscribe(listener) {
            const view = page.defaultView;
            view?.addEventListener('resize', listener);
            return () => { view?.removeEventListener('resize', listener); };
        },
    };
}
