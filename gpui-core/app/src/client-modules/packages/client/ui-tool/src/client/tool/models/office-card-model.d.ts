/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type {} from "../../../../../../../../client-types/packages/client/ui-chat/src/client/index.js";
import type { LocaleKeysOf } from "../../../../../ui-slots/src/client/index.js";
import type { ToolCallBlock } from "../../../../../ui-conversation/src/client/contract/records.js";
type OfficeTitleKey = Extract<LocaleKeysOf<'conversation'>, 'tool.title.officeRender' | 'tool.title.officeConvert' | 'tool.title.officeRecalculate' | 'tool.title.generic'>;
export interface OfficeRowModel {
    titleKey: OfficeTitleKey;
    summary: string;
    filePath: string | undefined;
}
export declare function officeRowModel(toolName: string, block: ToolCallBlock, cwd?: string, home?: string): OfficeRowModel;
export {};
