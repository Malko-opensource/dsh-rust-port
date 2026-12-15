import type {} from "../../../../../../ported/packages/client/locale/src/client/index.locale.js";
import type {} from "../../../../../../ported/packages/client/ui-open-in-app/src/client/index.locale.js";
declare module "../../../../../../client-modules/packages/client/ui-slots/src/client/index.js" {
    interface LocaleNamespaceMap {
        "common": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["common"];
        "open-in-app": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["open-in-app"];
    }
}
import type {} from "../../../../../../client-types/packages/client/ui-layout/src/client/index.js";
/// <reference types="react" preserve="true" />
import type { HostObservable, InjectFace, PropsLocale, PropsRuntime } from "../../../../../../client-modules/packages/client/ui-slots/src/client/index.js";
import { NS } from "../../../../../../ported/packages/client/ui-open-in-app/src/client/locales.ts";
import type { OpenInAppOutcome } from "../../../../../../client-modules/packages/client/ui-open-in-app/src/client/outcome.js";
export type OpenInAppToastState = Exclude<OpenInAppOutcome, {
    kind: 'skipped';
}> & {
    readonly seq: number;
};
export interface OpenInAppToastSource {
    /** Current notice for the overlay entry, or null while none shows. */
    readonly hooks: {
        readonly toast: HostObservable<OpenInAppToastState | null>;
    };
    /**
     * Announce failures on every device and acknowledged opens or reveals on mobile.
     * Desktop successes and skipped gestures leave the current notice unchanged.
     * @param outcome - settled native-open result.
     */
    readonly report: (outcome: OpenInAppOutcome) => void;
    /** Clear the shown notice. */
    readonly dismiss: () => void;
}
export type OpenInAppToastProps = PropsRuntime<'shell.overlay'> & PropsLocale<typeof NS> & InjectFace<Omit<OpenInAppToastSource, 'report'>>;
export {};
