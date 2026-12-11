export declare const NS = "sidechat";
export declare const zh: {
    command: string;
    'command.description': string;
    title: string;
    loading: string;
    openFailed: string;
    createFailed: string;
    noTurn: string;
    subagentSource: string;
};
export declare const en: Record<keyof typeof zh, string>;
export declare const ja: Record<keyof typeof zh, string>;
export declare const es: Record<keyof typeof zh, string>;
export declare const fr: Record<keyof typeof zh, string>;
export declare const de: Record<keyof typeof zh, string>;
export declare const ru: Record<keyof typeof zh, string>;
export declare const pt: Record<keyof typeof zh, string>;
declare module "../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js" {
    interface LocaleNamespaceMap {
        [NS]: keyof typeof zh;
    }
}
