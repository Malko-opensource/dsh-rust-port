/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type {} from "../../../../../../client-modules/packages/client/ui-sidebar-documentpreview/src/client/document/contract.js";
/// <reference types="react" preserve="true" />
import type { ObservableSnapshot } from "../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { InjectFace, PropsLocale, PropsRenderFactories, PropsRenderSlots, PropsRuntime, PropsStore } from "../../../../../../client-modules/packages/client/ui-slots/src/client/index.js";
import type { TextInjected } from "../../../../../../client-modules/packages/client/ui-sidebar-documentpreview/src/client/face.js";
import type { TextStore } from "../../../../../../client-modules/packages/client/ui-sidebar-documentpreview/src/client/store.js";
import type { DocumentPreviewDefinition } from "../../../../../../ported/packages/client/ui-sidebar-documentpreview/src/client/document/registry.ts";
export {};
export type { LoadedPage } from "../../../../../../client-types/packages/client/ui-sidebar-documentpreview/src/client/text/lines.js";
export interface TextPreviewInjected extends TextInjected {
    readonly hooks: {
        readonly documentPreviews: ObservableSnapshot<readonly DocumentPreviewDefinition[]>;
    };
}
export type TextPreviewProps = PropsRuntime<'sidebar.right.pane.tab'> & PropsRenderSlots<'sidebar.right.tab.document' | 'sidebar.right.tab.document.action' | 'sidebar.right.tab.document.actions' | 'sidebar.right.tab.document.unpreviewable'> & PropsRenderFactories & PropsStore<TextStore> & InjectFace<TextPreviewInjected> & PropsLocale<'sidebarDocumentPreview'>;
export {};
