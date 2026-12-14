import { FrameDiscardedError } from "./errors.js";
import { FrameRx } from "./rx.js";
import { adaptFrameForwardingBridge } from "./wire.js";
export class FrameForwardingClientService {
    bridge;
    constructor(ctx, textures) {
        const remote = ctx.remote.frameForwarding;
        const bridge = adaptFrameForwardingBridge(textures, remote);
        ctx.effect(() => () => { bridge.dispose(); });
        this.bridge = bridge;
        const events = ctx.remote.$stream({
            name: 'Frame-forwarding channel events', open: signal => remote.events(signal),
            ended: () => new Error('Frame-forwarding channel events ended.'),
        });
        void (async () => {
            for await (const frame of events) {
                frame.accept();
                bridge.apply(frame.value);
            }
        })().catch((error) => {
            ctx.logger.warn(error);
            bridge.fail(`Frame-forwarding channel events failed: ${error instanceof Error ? error.message : String(error)}`);
        });
        ctx.effect(() => () => events.dispose());
    }
    connect(rx) {
        return new FrameRx(rx, this.bridge);
    }
    discardReason(error) {
        return error instanceof FrameDiscardedError ? error.reason : undefined;
    }
}
