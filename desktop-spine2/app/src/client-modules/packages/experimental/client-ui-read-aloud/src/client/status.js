import { RemoteStreamCarrierError } from "../../../../../../gateway/client/index.js";
import { createSnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
export function observeStatus(ctx) {
    const state = createSnapshotStore({ state: 'unavailable' });
    const down = () => { state.set({ state: 'unavailable' }); };
    const stream = ctx.remote.$stream({
        name: 'Read-aloud status',
        open: signal => ctx.remote.readAloud.follow(signal),
        ended: () => new RemoteStreamCarrierError('Read-aloud status stream ended'),
        carrierFailed: down,
    });
    const following = (async () => {
        for await (const item of stream) {
            state.set(item.value);
            item.accept();
        }
    })().catch(down);
    return { state, dispose: async () => { await stream.dispose(); await following; } };
}
