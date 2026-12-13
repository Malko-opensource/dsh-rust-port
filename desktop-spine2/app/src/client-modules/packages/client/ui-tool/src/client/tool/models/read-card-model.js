import { abbreviateHomePath, relativizeToCwd } from "../../../../../../../../ported/packages/util/workspace-path/src/index.ts";
import { parsedToolCall, singleResultText } from "./raw-tool-call.js";
export const CHAT_READ_MAX_LINES = 8;
function positiveInteger(value) {
    return typeof value === 'number' && Number.isInteger(value) && value >= 1;
}
function validReadCall(block) {
    const call = parsedToolCall(block);
    if (call?.name !== 'read')
        return false;
    const { file_path: path, offset, limit } = call.args;
    if (typeof path !== 'string' || path.trim() === '')
        return false;
    if (offset !== undefined && !positiveInteger(offset))
        return false;
    if (limit !== undefined && !positiveInteger(limit))
        return false;
    return true;
}
function readMeta(meta) {
    if (typeof meta !== 'object' || meta === null || Array.isArray(meta))
        return null;
    const { path, offset, lines, totalLines, lang } = meta;
    if (typeof path !== 'string' || typeof offset !== 'number' || !Number.isInteger(offset) || offset < 1)
        return null;
    if (typeof totalLines !== 'number' || !Number.isInteger(totalLines) || totalLines < 0 || !Array.isArray(lines))
        return null;
    if (lang !== undefined && typeof lang !== 'string')
        return null;
    const narrowed = [];
    let previous = offset - 1;
    for (const line of lines) {
        if (typeof line !== 'object' || line === null || Array.isArray(line))
            return null;
        const { number, text } = line;
        if (typeof number !== 'number' || !Number.isInteger(number) || number < 1 || number <= previous)
            return null;
        if (number > totalLines || typeof text !== 'string')
            return null;
        previous = number;
        narrowed.push({ number, text });
    }
    return {
        path,
        offset,
        lines: narrowed,
        totalLines,
        ...lang === undefined ? {} : { lang },
    };
}
export function readCallLine(block) {
    if (!validReadCall(block))
        return undefined;
    const { offset } = parsedToolCall(block)?.args ?? {};
    return positiveInteger(offset) ? offset : undefined;
}
export function readCardModel(block, sessionCwd, home) {
    if (block.parentCallId !== undefined || !('kind' in block) || block.isError)
        return null;
    if (!validReadCall(block))
        return null;
    const meta = readMeta(block.meta);
    if (meta === null)
        return null;
    const text = singleResultText(block);
    if (text === undefined)
        return null;
    const body = /^<path>[^\n]*<\/path>\n<type>file<\/type>\n<content>\n([\s\S]*)\n<\/content>$/u.exec(text)?.[1];
    if (body === undefined)
        return null;
    return {
        label: abbreviateHomePath(relativizeToCwd(meta.path, sessionCwd), home),
        lines: meta.lines,
        totalLines: meta.totalLines,
        lang: meta.lang,
    };
}
