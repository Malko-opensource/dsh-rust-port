import type { PropsRuntime, SlotHookFactory } from "../../../../ui-slots/src/client/index.js";
import type { UseSidebarRightTabInfo } from "../../../../../../../client-types/packages/client/ui-sidebar-right/src/client/index.js";
import type { RefCallback } from "../../../../../../../presentation-types.js";
export interface DocumentTextPage {
    readonly offset: number;
    readonly text: string;
    readonly lines: number;
}
export type DocumentContent = {
    readonly kind: 'text';
    readonly text: string;
    readonly pages: readonly DocumentTextPage[];
    readonly eof: boolean;
} | {
    readonly kind: 'bytes';
    readonly data: Uint8Array<ArrayBuffer>;
} | {
    readonly kind: 'renderer';
    readonly revision: number;
    readonly loaded: (version: string) => void;
    readonly failed: () => void;
    readonly reload: () => void;
};
export interface DocumentBodyOwner {
    readonly addResource: (address: string) => void;
    readonly setResources: (addresses: readonly string[]) => void;
    readonly resourceAddress: string;
    readonly content: DocumentContent;
    readonly wrap: boolean;
    readonly scrollportRef: RefCallback<HTMLElement>;
}
declare module "../../../../ui-slots/src/client/index.js" {
    interface SlotMap {
        'sidebar.right.tab.document': {
            kind: 'keyed';
            scope: 'session';
            owner: DocumentBodyOwner;
            hookContext: UseSidebarRightTabInfo;
            inject: {
                hooks: {
                    tabInfo: SlotHookFactory<'sidebar.right.tab.document', UseSidebarRightTabInfo>;
                };
            };
        };
        'sidebar.right.tab.document.actions': {
            kind: 'list';
            scope: 'session';
            owner: {
                readonly absolutePath: string;
            };
        };
        'sidebar.right.tab.document.unpreviewable': {
            kind: 'list';
            scope: 'session';
            owner: {
                readonly absolutePath: string;
            };
        };
        'sidebar.right.tab.document.action': {
            kind: 'keyed';
            scope: 'session';
            owner: {
                readonly content: DocumentContent;
            };
            hookContext: UseSidebarRightTabInfo;
            inject: {
                hooks: {
                    tabInfo: SlotHookFactory<'sidebar.right.tab.document', UseSidebarRightTabInfo>;
                };
            };
        };
    }
}
export type DocumentPreviewProps = PropsRuntime<'sidebar.right.tab.document'>;
export declare const documentTabInfoFactory: SlotHookFactory<'sidebar.right.tab.document', UseSidebarRightTabInfo>;
