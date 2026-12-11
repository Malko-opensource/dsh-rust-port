export function registerWorkspaceAdd(ctx, controls) {
    const t = ctx.locale.bind('workspace');
    const addReason = () => ctx.slots.entries('sidebar.workspaces.directoryFlow').length === 0
        ? t('shortcut.noPicker')
        : controls.state.getSnapshot().directoryBusy ? t('shortcut.directoryBusy') : null;
    const register = (id, label, aliases, code, modifiers, webModifiers, resolve) => {
        ctx.effect(() => ctx.shortcuts.register({
            id: id, label, aliases, defaults: {
                'desktop:macos': { code, modifiers }, 'desktop:windows': { code, modifiers }, 'desktop:linux': { code, modifiers },
                'web:macos': { code, modifiers: webModifiers }, 'web:windows': { code, modifiers: webModifiers },
            },
            regions: ['page', 'editable'], modals: ['sidebar'], resolve,
        }), `ui-workspace: ${id}`);
    };
    register('workspace.add', () => t('workspace.add'), ['add workspace', 'open folder'], 'KeyO', ['primary'], ['primary', 'alt'], () => {
        const reason = addReason();
        return reason === null ? { status: 'handled', run: controls.add } : { status: 'blocked', reason };
    });
}
