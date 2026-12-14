import type {} from "../../../ui-renderer/src/client/index.js";
import { Service, type Context } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
declare module "../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        uiResponsive: UiResponsiveService;
    }
}
declare module "../../../../../../client-modules/packages/client/ui-slots/src/client/index.js" {
    interface GlobalStandardProps {
        useMediaQuery: (query: string) => boolean;
        useMobile: () => boolean;
    }
}
export default class UiResponsiveService extends Service {
    static inject: string[];
    constructor(ctx: Context);
}
