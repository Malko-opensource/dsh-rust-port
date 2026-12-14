/// <reference types="react" preserve="true" />
import { type ReactNode } from "../../../../../../../presentation-types.js";
import type { SettingsFormShell } from "../../../../../../../ported/packages/client/ui-primitives/src/client/settings-form/form-model.ts";
export interface SettingsFormLabels {
    /** Shown in place of the controls while the namespace is not served. */
    unavailable: string;
    /** Shown over the controls while the document is read-only. */
    readOnly: string;
    /** Shown beside the save after a save the Host did not accept. */
    saveFailed: string;
    /** The save control. */
    save: string;
    /** The save control while a save is crossing the wire. */
    saving: string;
}
export interface SettingsFormProps {
    /** The frame's copy. */
    labels: SettingsFormLabels;
    /** The form state: availability, writability, and what a save would do. */
    state: SettingsFormShell;
    /** Write every staged edit. */
    onSave: () => void;
    /** Drop every staged edit; the form calls it when it leaves the page. */
    onDiscard: () => void;
    /** The plugin's controls. */
    children: ReactNode;
}
export {};
