import { installReading } from "./read.js";
import { UiSessionStatus } from "./status.js";
export const inject = ['remote', 'remote.sessionStatus', 'remoteAccess', 'sessions', 'slots', 'uiSession'];
export function apply(ctx) {
    const status = new UiSessionStatus(ctx, ctx.sessions, ctx.uiSession.pendingInteractions);
    ctx.slots.provideRoot({ hooks: { sessionStatus: status } });
    installReading(ctx, status);
}
