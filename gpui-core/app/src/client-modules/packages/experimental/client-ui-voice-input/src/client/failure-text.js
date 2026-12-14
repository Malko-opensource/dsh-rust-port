import { RecordingError } from "../../../../../../ported/packages/experimental/client-ui-voice-input/src/client/audio.ts";
export function failureText(failure, t) {
    return failure instanceof RecordingError ? t(failure.kind)
        : t('failed', { message: failure instanceof Error ? failure.message : String(failure) });
}
