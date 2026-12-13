import { RemoteSnapshotStream } from "../../../../../../gateway/client/index.js";
import { installReadingAcknowledgements } from "./acknowledge.js";
const CARRIER_LOST = 'gateway/carrier-lost';
export function installReading(ctx, status) {
    const reading = status.reading;
    installReadingAcknowledgements(ctx, ctx.sessions, reading);
    let active;
    const granted = () => active !== undefined;
    ctx.remoteAccess.whenAccess('sessionStatus/follow', function* () {
        const token = {};
        active = token;
        const current = () => active === token;
        const stream = ctx.remote.$stream({
            name: 'Session reading state',
            open: signal => ctx.remote.sessionStatus.follow(signal),
            carrierFailed: () => { reading.disconnected(); },
            ended: () => Object.assign(new Error('Session reading state stream ended'), { code: CARRIER_LOST }),
        });
        const control = new RemoteSnapshotStream(stream, {
            name: 'Session reading state',
            isSnapshot: (frame) => frame.type === 'baseline',
            replace: (frame) => { if (current())
                reading.replace(frame.items); },
            update: (frame) => { if (current())
                reading.accept(frame.state); },
            failed: (error) => {
                reading.disconnected();
                console.error('[session-status] Reminders could not be synchronized. Reload the page to reconnect:', error);
            },
        });
        control.start();
        yield async () => {
            active = undefined;
            reading.disconnected();
            await control.dispose();
            if (!granted())
                reading.disconnected();
        };
    });
}
