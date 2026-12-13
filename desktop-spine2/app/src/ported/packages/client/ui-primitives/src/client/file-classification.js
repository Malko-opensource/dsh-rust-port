import { classifyCodeFileType } from "./code-file-types.ts";
const EXTENSION_TYPES = new Map(Object.entries({
    scss: 'code',
    sass: 'code',
    less: 'code',
    vue: 'code',
    svelte: 'code',
    astro: 'code',
    bat: 'code',
    cmd: 'code',
    csv: 'excel',
    tsv: 'excel',
    html: 'html',
    htm: 'html',
    png: 'image',
    jpg: 'image',
    jpeg: 'image',
    gif: 'image',
    svg: 'image',
    webp: 'image',
    avif: 'image',
    bmp: 'image',
    ico: 'image',
    tif: 'image',
    tiff: 'image',
    heic: 'image',
    heif: 'image',
    md: 'markdown',
    mdx: 'markdown',
    markdown: 'markdown',
    pdf: 'pdf',
    ppt: 'ppt',
    pptx: 'ppt',
    key: 'ppt',
    mp4: 'video',
    mov: 'video',
    m4v: 'video',
    webm: 'video',
    mkv: 'video',
    avi: 'video',
    mpg: 'video',
    mpeg: 'video',
    doc: 'word',
    docx: 'word',
    rtf: 'word',
    odt: 'word',
    pages: 'word',
    xls: 'excel',
    xlsx: 'excel',
    xlsm: 'excel',
    xlsb: 'excel',
    xlt: 'excel',
    xltx: 'excel',
    xltm: 'excel',
    ods: 'excel',
    ots: 'excel',
    fods: 'excel',
    numbers: 'excel',
}));
const NAME_TYPES = new Map(Object.entries({
    changelog: 'markdown',
    contributing: 'markdown',
    readme: 'markdown',
}));
function basename(path) {
    return path.slice(Math.max(path.lastIndexOf('/'), path.lastIndexOf('\\')) + 1);
}
function fileExtension(path) {
    const name = basename(path);
    const dot = name.lastIndexOf('.');
    return dot < 0 ? '' : name.slice(dot + 1);
}
function classifyFileType(path, context) {
    const name = basename(path).toLowerCase();
    const extension = fileExtension(name).toLowerCase();
    return classifyCodeFileType(name, extension, context)
        ?? NAME_TYPES.get(name)
        ?? EXTENSION_TYPES.get(extension)
        ?? 'other';
}
export { fileExtension, classifyFileType };
