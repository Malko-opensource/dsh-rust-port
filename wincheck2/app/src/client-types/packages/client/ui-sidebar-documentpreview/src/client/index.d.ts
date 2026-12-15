/// <reference types="react" preserve="true" />
import type {} from "../../../../../../gateway/declarations/packages/api/gateway/src/client/index.js";
import type {} from "../../../../../../client-modules/packages/client/resources/src/client/contract.js";
import type {} from "../../../ui-renderer/src/client/index.js";
import type {} from "../../../ui-context-menu/src/client/index.js";
import type {} from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type {} from "../../../locale/src/client/index.js";
export {};
import type {} from "../../../ui-renderer/src/client/index.js";
import type {} from "../../../ui-session/src/client/index.js";
import type {} from "../../../ui-sidebar-right/src/client/index.js";
import type {} from "../../../../../../gateway/declarations/packages/api/gateway/src/client/index.js";
import type {} from "../../../../../../gateway/declarations/packages/api/workspace-files/src/__generated_remote_client__.js";
import type { Context as ClientContext } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { WorkspaceFileParams } from "../../../../../../client-modules/packages/api/workspace-files/src/client/types.js";
import { DocumentPreviewRegistry } from "../../../../../../ported/packages/client/ui-sidebar-documentpreview/src/client/document/registry.ts";
import type { SyncedConfig } from "../../../../../../gateway/declarations/packages/client/config/src/types.js";
import type { DocumentPreviewConfig } from "../types.js";
export type { SidebarDocumentPreviewKey } from "../../../../../../ported/packages/client/ui-sidebar-documentpreview/src/client/locales.ts";
export type { TextPreviewProps } from "../../../../../../client-type-fragments/packages/client/ui-sidebar-documentpreview/src/client/TextPreview.js";
export type { TextInjected } from "../../../../../../client-modules/packages/client/ui-sidebar-documentpreview/src/client/face.js";
export type { ReadDocumentBytes, DocumentFileBytes, ReadWorkspaceFilePage, SessionFile, WorkspaceFilesReadRemote } from "../../../../../../client-modules/packages/client/ui-sidebar-documentpreview/src/client/rpc.js";
export type { TextPage, TextState, TextStore, TextTabState } from "../../../../../../client-modules/packages/client/ui-sidebar-documentpreview/src/client/store.js";
export type { DocumentContent, DocumentPreviewProps, DocumentTextPage } from "../../../../../../client-modules/packages/client/ui-sidebar-documentpreview/src/client/document/contract.js";
export type { DocumentLoadMode, DocumentPreviewDefinition } from "../../../../../../ported/packages/client/ui-sidebar-documentpreview/src/client/document/registry.ts";
declare module "../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        documentPreviews: DocumentPreviewRegistry;
    }
}
declare module "../../../ui-sidebar-right/src/client/index.js" {
    interface SidebarRightResourceParamsMap {
        file: WorkspaceFileParams;
    }
    interface SidebarRightTabParamsMap {
        'compaction-summary': {
            readonly summaryMarkdown: string;
        };
    }
}
declare module "../../../../../../client-modules/packages/client/ui-slots/src/client/index.js" {
    interface LocaleNamespaceMap {
        sidebarDocumentPreview: import("../../../../../../ported/packages/client/ui-sidebar-documentpreview/src/client/locales.ts").SidebarDocumentPreviewKey;
    }
}
export declare const inject: string[];
export declare function apply(ctx: ClientContext, config: SyncedConfig<DocumentPreviewConfig>): void;
export type { OfficeBodyProps } from "./office/OfficeBody.js";
