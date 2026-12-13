export function createIdMinter(seed = 0) {
    let counter = seed;
    const next = ((prefix) => {
        counter += 1;
        return `${prefix}${counter}`;
    });
    return { next };
}
export function createInitialState(minter, makeInitialTab, mode = 'push') {
    const paneId = minter.next('pane');
    const initial = makeInitialTab?.(minter.next('tab'));
    return {
        nodes: {
            [paneId]: {
                kind: 'pane',
                id: paneId,
                host: 'dock',
                tabs: initial === undefined ? [] : [initial.id],
                activeTabId: initial?.id,
                rect: undefined,
            },
        },
        tabs: initial === undefined ? {} : { [initial.id]: initial },
        rootId: paneId,
        floats: [],
        activePaneId: paneId,
        expanded: false,
        mode,
    };
}
