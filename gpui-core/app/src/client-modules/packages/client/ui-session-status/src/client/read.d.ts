/// <reference types="react" preserve="true" />
import type {} from "../../../../../../client-types/packages/api/remote-access/src/client/mount.js";
import type {} from "../../../../../../gateway/declarations/packages/api/remote-access/src/types.js";
export {};
import type {} from "../../../../../../client-types/packages/api/session-controller/src/client/index.js";
/** Host reading records installed under the Session status table: the access-gated stream and acknowledgements. */
import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { UiSessionStatus } from "./status.js";
/**
 * Follow Host reading records into the status table's reading model and acknowledge reading in the visible main view.
 * The stream runs only while the current Peer may follow it, so a LiveShare viewer opens no stream and keeps
 * `readingReady` false; carrier reconnection replaces the complete reading baseline.
 * @param ctx - Client root context with `remote`, `remoteAccess`, and `sessions`.
 * @param status - status table whose reading model receives the records.
 */
export declare function installReading(ctx: Context, status: UiSessionStatus): void;
