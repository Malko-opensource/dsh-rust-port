import { SESSION_MODES } from "../../../../../../ported/packages/experimental/liveshare/src/client/viewer-capabilities.ts";
export function sessionModeOptions(t) {
    return SESSION_MODES.map(mode => ({
        value: mode,
        label: t(`dialog.sessionMode.${mode}`),
    }));
}
