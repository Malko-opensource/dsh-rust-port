export function installReadingAcknowledgements(ctx, sessions, reading) {
    if (typeof document === 'undefined')
        return;
    let selected;
    let binding;
    let releaseBinding = () => { };
    let entered;
    let attemptedTurn;
    let frame;
    let active = true;
    let pending;
    const visible = () => document.visibilityState === 'visible' && document.hasFocus();
    const schedule = () => {
        if (!active || frame !== undefined || !visible())
            return;
        frame = requestAnimationFrame(() => {
            frame = undefined;
            acknowledge();
        });
    };
    const acknowledge = () => {
        const snapshot = reading.state.getSnapshot();
        const record = selected === undefined ? undefined : snapshot.items[selected];
        if (!visible() || !snapshot.ready || binding?.session.getSnapshot().openState !== 'open')
            return;
        if (record === undefined || pending !== undefined || attemptedTurn === record.completedTurn)
            return;
        const clearing = entered === record.sessionId;
        if (!clearing && record.completedTurn <= record.readTurn)
            return;
        const received = record.completedTurn === 0 || binding.eventSource.getSnapshot().entries.some(({ event }) => (event.type === 'turn/end' && event.data.turn >= record.completedTurn)
            || (event.type === 'turn/start' && event.data.turn > record.completedTurn));
        if (!received)
            return;
        attemptedTurn = record.completedTurn;
        entered = undefined;
        pending = reading.acknowledge(record.sessionId, record.completedTurn, clearing).catch((error) => {
            console.error('[session-status] Reading acknowledgement could not be confirmed. Reopen the Session to refresh its state:', error);
        }).finally(() => { pending = undefined; schedule(); });
    };
    const settleEntry = () => {
        const snapshot = reading.state.getSnapshot();
        if (snapshot.ready && entered !== undefined && !snapshot.items[entered]?.manualUnread)
            entered = undefined;
    };
    const update = () => {
        const list = sessions.list.getSnapshot();
        const id = Object.values(list.byId).find(row => (row.retainedBy.mainView ?? 0) > 0)?.id;
        const next = id === undefined ? undefined : sessions.binding(id);
        if (id !== selected || next !== binding) {
            releaseBinding();
            if (id !== selected) {
                entered = id;
                settleEntry();
            }
            selected = id;
            binding = next;
            attemptedTurn = undefined;
            const releaseSession = next?.session.subscribe(schedule);
            const releaseEvents = next?.eventSource.subscribe(schedule);
            releaseBinding = () => { releaseSession?.(); releaseEvents?.(); };
        }
        schedule();
    };
    const focus = () => {
        attemptedTurn = undefined;
        schedule();
    };
    ctx.effect(() => {
        const releaseList = sessions.list.subscribe(update);
        const releaseReading = reading.state.subscribe(() => {
            settleEntry();
            schedule();
        });
        document.addEventListener('visibilitychange', focus);
        window.addEventListener('focus', focus);
        window.addEventListener('blur', focus);
        update();
        return async () => {
            active = false;
            releaseList();
            releaseReading();
            releaseBinding();
            document.removeEventListener('visibilitychange', focus);
            window.removeEventListener('focus', focus);
            window.removeEventListener('blur', focus);
            if (frame !== undefined)
                cancelAnimationFrame(frame);
            await pending;
        };
    }, 'session-status: visible reading acknowledgement');
}
