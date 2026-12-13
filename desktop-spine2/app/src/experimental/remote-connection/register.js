// Port of packages/client/remote-connection/src/client/index.ts, desktop profile: the plugin mounts the generated
// remoteConnection Remote and, under Desktop (globalThis.dshDesktop, set by browser-host.js), registers nothing else.
// Browser profile only, deferred: the settings section (settings.section 'remote-connection' with
// settings.remoteConnection.content/.extensions), the copy and pairing toasts (shell.overlay), the pairing resource and
// the polling controllers. Porting them needs a QR encoder dependency (qrcode.react renders the login QR).
import remoteConnectionRemote from '../../gateway/remotes/owners/dsh-client-remote-connection.js';

export const name = '@deepseek-ai/dsh-client-remote-connection';
/** Services consumed by the settings registration (same list as the original). */
export const inject = ['slots', 'locale', 'remote', 'remoteAccess', 'resources'];

/**
 * Mount the Remote; the browser settings registrations are not ported (see above).
 * @param ctx - Client context providing the authenticated Remote.
 * @returns After the generated service is ready.
 */
export async function apply(ctx) {
  await ctx.remote.$mount(remoteConnectionRemote);
  if ('dshDesktop' in globalThis) return;
}
