import type {} from "../../../../../../client-types/packages/client/ui-sidebar-documentpreview/src/client/index.js";
/// <reference types="react" preserve="true" />
import type { PropsLocale, PropsRuntime, PropsStore } from "../../../../../../client-modules/packages/client/ui-slots/src/client/index.js";
import type { PresentationStore } from "../../../../../../client-modules/packages/experimental/client-ui-office-frame-forwarding/src/client/presentation-store.js";
import type { OfficePreviewClient } from "../../../../../../client-types/packages/experimental/client-ui-office-frame-forwarding/src/client/service.js";
export type PreviewProps = PropsRuntime<'sidebar.right.tab.document.office.native'> & PropsLocale<'desktopOffice'> & PropsStore<PresentationStore> & {
    readonly office: OfficePreviewClient;
};
export {};
