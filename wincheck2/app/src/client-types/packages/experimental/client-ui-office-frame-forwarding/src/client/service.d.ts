import type {} from "../../../../../../client-modules/packages/experimental/frame-forwarding/src/client/mount.js";
import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { FrameForwardingClient } from "../../../../../../client-modules/packages/experimental/frame-forwarding/src/client/api.js";
import { OfficeConnection } from "./connection.js";
import { RetainedOfficeViews } from "../../../../../../client-modules/packages/experimental/client-ui-office-frame-forwarding/src/client/retained-views.js";
export declare class OfficePreviewClient {
    readonly connection: OfficeConnection;
    readonly views: RetainedOfficeViews;
    constructor(ctx: Context, frames: FrameForwardingClient);
}
