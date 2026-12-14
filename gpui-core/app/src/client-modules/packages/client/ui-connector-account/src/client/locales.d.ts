export declare const NS = "connectorAccount";
export declare const zh: {
    close: string;
    'action.cancel': string;
    'activation.later': string;
    'failure.details': string;
    'notice.action-failed': string;
};
export type ConnectorAccountKey = keyof typeof zh;
export declare const en: Record<ConnectorAccountKey, string>;
export declare const ja: Record<ConnectorAccountKey, string>;
export declare const es: Record<ConnectorAccountKey, string>;
export declare const fr: Record<ConnectorAccountKey, string>;
export declare const de: Record<ConnectorAccountKey, string>;
export declare const ru: Record<ConnectorAccountKey, string>;
export declare const pt: Record<ConnectorAccountKey, string>;
declare module "../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js" {
    interface LocaleNamespaceMap {
        connectorAccount: ConnectorAccountKey;
    }
}
