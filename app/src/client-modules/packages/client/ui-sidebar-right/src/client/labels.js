export function dockLabels(t, split, close) {
    return {
        emptyPane: t('dock.emptyPane'),
        splitPane: t('dock.splitPane'),
        splitPaneShortcut: split?.aria,
        splitPaneKeys: split?.keys,
        splitPaneDisabled: t('dock.splitPaneDisabled'),
        splitPaneNarrow: t('dock.splitPaneNarrow'),
        closeTab: t('dock.closeTab'),
        closeTabShortcut: close?.aria,
        closeTabKeys: close?.keys,
        addTab: t('dock.addTab'),
        dockFloat: t('dock.dockFloat'),
        closeFloat: t('dock.closeFloat'),
        dropZone: {
            center: t('dock.drop.center'),
            left: t('dock.drop.left'),
            right: t('dock.drop.right'),
            top: t('dock.drop.top'),
            bottom: t('dock.drop.bottom'),
        },
    };
}
