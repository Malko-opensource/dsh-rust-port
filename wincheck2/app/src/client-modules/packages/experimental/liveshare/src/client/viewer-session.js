export function openSharedSession(ctx) {
    const target = globalThis.__DSH_LIVESHARE_VIEWER__;
    if (target === undefined || target.sessionId === '')
        return;
    const sessions = ctx.get('sessions');
    if (sessions === undefined)
        return;
    const wanted = target.sessionId;
    const listed = () => sessions.list.getSnapshot().byId[wanted] !== undefined;
    const open = () => { ctx.uiWorkspace.openSession(wanted); };
    if (listed()) {
        open();
        return;
    }
    ctx.effect(() => {
        let opened = false;
        const onListed = () => {
            if (opened || !listed())
                return;
            opened = true;
            unsubscribe();
            open();
        };
        const unsubscribe = sessions.list.subscribe(onListed);
        return () => { unsubscribe(); };
    }, 'liveshare: open the shared viewer Session');
}
