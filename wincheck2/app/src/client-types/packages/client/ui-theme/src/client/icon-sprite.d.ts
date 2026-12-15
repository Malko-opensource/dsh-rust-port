/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { IconSymbolId } from "../../../../../../ported/packages/client/ui-primitives/src/client/icons/artwork.ts";
export type IconReplacements = Readonly<Partial<Record<IconSymbolId, string>>>;
export declare function installIconSprite(ctx: Context, icons: IconReplacements | undefined): void;
