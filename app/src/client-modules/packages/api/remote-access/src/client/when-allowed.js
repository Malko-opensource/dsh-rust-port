export function whenAllowed(ctx, answer, callback, label) {
    const disposeController = ctx.effect(() => {
        let installed;
        let stopped = false;
        const uninstall = () => {
            const dispose = installed;
            installed = undefined;
            dispose?.();
        };
        const reconcile = () => {
            if (stopped)
                return;
            const allowed = answer.getSnapshot();
            if (allowed === (installed !== undefined))
                return;
            if (!allowed) {
                uninstall();
                return;
            }
            const disposeEffect = ctx.effect(callback, `${label}: allowed`);
            installed = () => { void disposeEffect(); };
        };
        const unsubscribe = answer.subscribe(() => { changed(); });
        const stop = () => {
            if (stopped)
                return;
            stopped = true;
            unsubscribe();
            uninstall();
        };
        const changed = () => {
            try {
                reconcile();
            }
            catch (error) {
                stop();
                if (error?.code === 'INACTIVE_EFFECT')
                    return;
                const failure = error instanceof Error ? error : new Error(String(error));
                queueMicrotask(() => { throw failure; });
            }
        };
        try {
            reconcile();
        }
        catch (error) {
            stop();
            throw error;
        }
        return stop;
    }, label);
    return () => { void disposeController(); };
}
