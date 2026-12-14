import type {} from "../../../../../../gateway/declarations/packages/api/gateway/src/client/index.js";
import { Service, type Context } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
export type {} from "../../../../../../gateway/declarations/packages/client/product-analytics/src/__generated_remote_client__.js";
import type { ProductEventMap } from "../../../../../../gateway/declarations/packages/client/product-analytics/src/events.js";
export type { AnalyticsPreset, EntryAnalyticsRegion, ProductEvent, ProductEventMap, SidebarAnalyticsEntry, SidebarAnalyticsPosition, TrackProductEvent, } from "../../../../../../gateway/declarations/packages/client/product-analytics/src/events.js";
declare module "../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        productAnalytics: DesktopAnalytics;
    }
}
declare class DesktopAnalytics extends Service {
    private collecting;
    private readonly submit;
    constructor(ctx: Context);
    get enabled(): boolean;
    track<K extends keyof ProductEventMap>(name: K, attributes: ProductEventMap[K], timestamp?: number): void;
}
export declare const inject: string[];
export declare function apply(ctx: Context): void;
