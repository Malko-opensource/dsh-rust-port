import type { Context } from '../../app/src/ported/vendor/cordis/src/index.js';
import type { ClientRemote, RemoteResult } from '../../app/src/gateway/remotes/index.js';
import type { RemoteStreamHandle } from '../../app/src/gateway/protocol/index.js';

declare const ctx: Context;
const remote: ClientRemote = ctx.remote;
const enabled: Promise<RemoteResult<boolean>> = remote.productAnalytics.enabled();
const policy: RemoteStreamHandle<boolean, never> = remote.productAnalytics.watchPolicy();
remote.credentials.describe(['first']);
// @ts-expect-error The original Remote accepts an array of strings.
remote.credentials.describe('first');
// @ts-expect-error Cancellation accepts an AbortSignal.
remote.productAnalytics.watchPolicy(1);
export type { enabled, policy };
