import type { ImageAttachmentLimits } from "../../../../../../gateway/declarations/packages/attachment/attachment/src/index.js";
import type { Translate } from "../../../ui-slots/src/client/index.js";
import type { ConversationKey } from "../../../../../../ported/packages/client/ui-conversation/src/client/locales.ts";
export declare function imageSizeText(bytes: number): string;
export declare function attachmentErrorText(t: Translate<ConversationKey>, reason: string, limits?: ImageAttachmentLimits): string;
