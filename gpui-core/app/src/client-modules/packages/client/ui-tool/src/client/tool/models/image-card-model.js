import { parsedToolCall } from "./raw-tool-call.js";
function positiveInteger(value) {
    return typeof value === 'number' && Number.isInteger(value) && value > 0;
}
const IMAGE_ENVELOPE = /^<path>[^\n]*<\/path>\n<type>image<\/type>\n<content>\n[\s\S]*\n<\/content>$/u;
const IMAGE_MEDIA_TYPES = new Set([
    'image/png', 'image/jpeg', 'image/webp', 'image/gif',
]);
function isImageMediaType(value) {
    return IMAGE_MEDIA_TYPES.has(value);
}
function imageMeta(meta) {
    if (typeof meta !== 'object' || meta === null || Array.isArray(meta))
        return null;
    const { path } = meta;
    if (typeof path !== 'string' || path === '')
        return null;
    return { path };
}
function imageReferences(content) {
    const refs = [];
    for (const part of content) {
        if (typeof part !== 'object' || part === null)
            continue;
        const { type, attachment } = part;
        if (type !== 'image')
            continue;
        if (typeof attachment !== 'object' || attachment === null || Array.isArray(attachment))
            return null;
        const { attachmentId, mediaType, bytes, width, height, name, originalDimensions, } = attachment;
        if (typeof attachmentId !== 'string' || attachmentId === '')
            return null;
        if (typeof mediaType !== 'string' || !isImageMediaType(mediaType))
            return null;
        if (!positiveInteger(bytes) || !positiveInteger(width) || !positiveInteger(height))
            return null;
        if (name !== undefined && typeof name !== 'string')
            return null;
        let inputDimensions;
        if (originalDimensions !== undefined) {
            if (typeof originalDimensions !== 'object' || originalDimensions === null || Array.isArray(originalDimensions))
                return null;
            const { width: inputWidth, height: inputHeight } = originalDimensions;
            if (!positiveInteger(inputWidth) || !positiveInteger(inputHeight))
                return null;
            inputDimensions = { width: inputWidth, height: inputHeight };
        }
        refs.push({
            attachmentId: attachmentId,
            mediaType,
            bytes,
            width,
            height,
            ...name === undefined ? {} : { name },
            ...inputDimensions === undefined ? {} : { originalDimensions: inputDimensions },
        });
    }
    return refs.length > 0 ? refs : null;
}
function extraTexts(content) {
    const parts = content.flatMap(part => part.type === 'text' && typeof part.text === 'string' && !IMAGE_ENVELOPE.test(part.text)
        ? [part.text]
        : []);
    return parts.length > 0 ? parts.join('\n') : null;
}
function fullyRendered(content) {
    return content.every((part) => {
        if (typeof part !== 'object' || part === null)
            return false;
        const { type, text } = part;
        return type === 'image' || (type === 'text' && typeof text === 'string');
    });
}
export function imageCardModel(block) {
    if (!('kind' in block) || block.isError)
        return null;
    const call = parsedToolCall(block);
    if (call?.name !== 'read_image')
        return null;
    const { file_path: filePath } = call.args;
    if (typeof filePath !== 'string' || filePath.trim() === '')
        return null;
    const metaPath = imageMeta(block.meta)?.path;
    const path = metaPath ?? (block.parentCallId !== undefined ? filePath : null);
    if (path === null)
        return null;
    if (!fullyRendered(block.content))
        return null;
    const refs = imageReferences(block.content);
    if (refs === null)
        return null;
    if (!block.content.some(part => part.type === 'text' && typeof part.text === 'string' && IMAGE_ENVELOPE.test(part.text)))
        return null;
    return {
        path,
        images: refs.map(ref => ({ attachment: ref })),
        extraText: extraTexts(block.content),
    };
}
