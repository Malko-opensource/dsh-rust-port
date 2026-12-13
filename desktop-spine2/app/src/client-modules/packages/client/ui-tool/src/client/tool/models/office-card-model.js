import { abbreviateHomePath, isAbsoluteWorkspacePath, relativizeToCwd } from "../../../../../../../../ported/packages/util/workspace-path/src/index.ts";
import { recordedAbsolutePath } from "../../../../../../../../ported/packages/client/ui-tool/src/client/tool/models/recorded-path.ts";
const TITLE_KEYS = {
    document_render: 'tool.title.officeRender',
    document_convert: 'tool.title.officeConvert',
    document_recalculate: 'tool.title.officeRecalculate',
    office_render: 'tool.title.officeRender',
    office_convert: 'tool.title.officeConvert',
    office_recalculate: 'tool.title.officeRecalculate',
};
function completeText(block, key) {
    const value = block.args.complete(key) ? block.args.text(key) : undefined;
    return value !== undefined && value !== '' && block.args.complete(key) ? value : undefined;
}
export function officeRowModel(toolName, block, cwd, home) {
    const titleKey = TITLE_KEYS[toolName] ?? 'tool.title.generic';
    const input = completeText(block, 'input');
    const format = TITLE_KEYS[toolName] === 'tool.title.officeRender' ? undefined : completeText(block, 'format');
    const short = (path) => abbreviateHomePath(relativizeToCwd(path, cwd), home);
    const summary = input === undefined ? '' : format === undefined ? short(input) : `${short(input)} → ${format}`;
    const recorded = 'kind' in block ? recordedAbsolutePath(block.meta, 'path') : undefined;
    const filePath = recorded ?? (input !== undefined && isAbsoluteWorkspacePath(input) ? input : undefined);
    return { titleKey, summary, filePath };
}
