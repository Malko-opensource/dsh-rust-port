/// <reference types="react" preserve="true" />
import { type ReactNode } from "../../../../../../../presentation-types.js";
import type { PropsLocale, PropsRenderSlots, PropsStore, SlotHookFactory } from "../../../../../../../client-modules/packages/client/ui-slots/src/client/index.js";
import type { TabId } from "../../../../../../../client-modules/packages/client/ui-dockkit/src/client/contract/types.js";
import type { UseSidebarRightTabInfo } from "../../../../ui-sidebar-right/src/client/index.js";
import type { DocumentBodyOwner, DocumentPreviewProps, DocumentContent } from "../../../../../../../client-modules/packages/client/ui-sidebar-documentpreview/src/client/document/contract.js";
import type { OfficeLoadInjected } from "./face.js";
import type { OfficeStore } from "./store.js";
export interface OfficeNativeOwner extends Pick<DocumentBodyOwner, 'resourceAddress' | 'content'> {
    readonly onNativeUnavailable: () => void;
}
declare module "../../../../../../../client-modules/packages/client/ui-slots/src/client/index.js" {
    interface SlotMap {
        'sidebar.right.tab.document.office.native.action': {
            kind: 'single';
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
        'sidebar.right.tab.document.office.native': {
            kind: 'single';
            scope: 'session';
            owner: OfficeNativeOwner;
            hookContext: UseSidebarRightTabInfo;
            inject: {
                hooks: {
                    tabInfo: SlotHookFactory<'sidebar.right.tab.document', UseSidebarRightTabInfo>;
                };
            };
        };
        'sidebar.right.tab.document.office.spreadsheet': {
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
        'sidebar.right.tab.document.office.pdf': {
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
    }
}
export interface OfficeBodyInjected extends OfficeLoadInjected {
    readonly retainTab: (tab: TabId, signal: AbortSignal) => void;
}
export type OfficeBodyProps = DocumentPreviewProps & PropsStore<OfficeStore> & OfficeBodyInjected & PropsLocale<'sidebarOffice'> & PropsRenderSlots<'sidebar.right.tab.document.office.pdf' | 'sidebar.right.tab.document.office.native' | 'sidebar.right.tab.document.office.spreadsheet'>;
export declare function OfficeBody(props: OfficeBodyProps): ReactNode;
