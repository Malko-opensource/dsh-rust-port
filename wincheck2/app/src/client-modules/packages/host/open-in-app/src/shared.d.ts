export declare const OPEN_IN_APP_APPS_PATH = "/open-in-app/apps";
export declare const OPEN_IN_APP_APPS_ROUTE: string;
export declare const OPEN_IN_APP_ICON_PREFIX_PATH = "/open-in-app/icon";
export declare const OPEN_IN_APP_ICON_PREFIX_ROUTE: string;
export declare const OPEN_IN_APP_OPEN_PATH = "/open-in-app/open";
export declare const OPEN_IN_APP_OPEN_ROUTE: string;
export interface OpenInAppAppsPayload {
    readonly apps: readonly string[];
}
export interface OpenInAppOpenPayload {
    readonly app: string;
    readonly path: string;
}
