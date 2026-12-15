import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { SharedTextureClientExport } from "../../../../../../client-types/packages/shared-texture/shared-texture/src/types.js";
export type { SharedTextureClientExport, SharedTextureHostExport, SharedTextureLease } from "../../../../../../client-types/packages/shared-texture/shared-texture/src/types.js";
declare module "../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        sharedTexture: SharedTextureClientExport;
    }
}
export declare function apply(ctx: Context): void;
