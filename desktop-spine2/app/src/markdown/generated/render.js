import { element, Fragment, createElement, mounted, memoCell, stateCell, widgetNames } from "../elements.svelte.js";
import {sessionHoverSource} from "../session-image-hover.js";
import clsx from "clsx";
import { normalizeUri } from "micromark-util-sanitize-uri";
import { FenceCodeBlock, FenceMathBlock } from "./FenceBlocks.js";
import { isExplicitFilePath, parseFileLink } from "../../ported/packages/client/ui-primitives/src/client/markdown/file-link.ts";
import { renderTexToReact } from "./katex.js";
import { LinkIconMedium, classifyLinkPath } from "./LinkIcon.js";
const HoverCard = widgetNames.HoverCard;
const DraggableImage = widgetNames.DraggableImage;
const ImageLightbox = widgetNames.ImageLightbox;
const ImagePreview = widgetNames.ImagePreview;
import css from "../../ported/packages/client/ui-primitives/src/client/markdown/MarkdownText.module.css";
function sanitizeUrl(url) {
    if (isExplicitFilePath(url))
        return '';
    try {
        switch (new URL(url).protocol) {
            case 'javascript:':
            case 'vbscript:':
            case 'data:':
            case 'blob:':
                return '';
            default:
                return url;
        }
    }
    catch {
        return '';
    }
}
function remoteImageUrl(url) {
    try {
        const protocol = new URL(url).protocol;
        return protocol === 'http:' || protocol === 'https:' ? url : undefined;
    }
    catch {
        return undefined;
    }
}
const DESKTOP_MEDIA_ROUTES = [
    'dsh-app://app/api/file?', 'dsh-app://app/api/plugin-market/detail-file?', 'dsh-app://app/api/plugin-manager/detail-file?',
];
function vocabularyImageUrl(url) {
    try {
        const protocol = new URL(url).protocol;
        return protocol === 'http:' || protocol === 'https:' || protocol === 'blob:' || protocol === 'data:'
            || DESKTOP_MEDIA_ROUTES.some(route => url.startsWith(route))
            ? url
            : undefined;
    }
    catch {
        return undefined;
    }
}
function imageSource(url, pathImages, load) {
    const remote = remoteImageUrl(sanitizeUrl(normalizeUri(url)));
    if (remote !== undefined)
        return remote;
    const rewritten = pathImages?.resolve(url);
    const allowed = rewritten === undefined ? undefined : vocabularyImageUrl(rewritten);
    return allowed === undefined ? undefined : freshImageUrl(allowed, load);
}
let imageLoads = 0;
const nextImageLoad = () => ++imageLoads;
function freshImageUrl(url, load) {
    let fresh;
    try {
        fresh = new URL(url);
    }
    catch {
        return url;
    }
    if (!fresh.pathname.endsWith('/api/file'))
        return url;
    fresh.search = `${fresh.search === '' ? '?' : `${fresh.search}&`}load=${load}`;
    return fresh.href;
}
export function createReferenceTargets() {
    return { definitions: new Map(), footnotes: new Map() };
}
export function collectReferenceTargets(nodes, targets) {
    for (const node of nodes) {
        if (node.type === 'definition') {
            const id = node.identifier.toUpperCase();
            if (!targets.definitions.has(id))
                targets.definitions.set(id, node);
        }
        else if (node.type === 'footnoteDefinition') {
            const id = node.identifier.toUpperCase();
            if (!targets.footnotes.has(id))
                targets.footnotes.set(id, node);
        }
        if ('children' in node)
            collectReferenceTargets(node.children, targets);
    }
}
export function renderBlocks(blocks, context) {
    return blocks
        .map(block => renderNode(block.node, block.key, context))
        .filter(element => element !== null);
}
export function wrapBlockChildren(elements, edges) {
    const wrapped = [];
    for (const element of elements) {
        if (edges || wrapped.length > 0)
            wrapped.push('\n');
        wrapped.push(element);
    }
    if (edges && elements.length > 0)
        wrapped.push('\n');
    return wrapped;
}
function renderBlockEntries(blocks, context) {
    const entries = [];
    for (const [index, block] of blocks.entries()) {
        if (block.type === 'paragraph') {
            entries.push({ paragraph: renderChildren(block.children, context) });
        }
        else {
            const element = renderNode(block, index, context);
            if (element !== null)
                entries.push({ element });
        }
    }
    return entries;
}
function renderChildren(nodes, context) {
    return nodes.map((node, index) => renderNode(node, index, context));
}
function renderNode(node, key, context) {
    switch (node.type) {
        case 'text':
            return node.value;
        case 'paragraph':
            return element("p", { key: key }, renderChildren(node.children, context));
        case 'heading':
            return createElement(`h${node.depth}`, { key }, ...renderChildren(node.children, context));
        case 'blockquote':
            return (element("blockquote", { key: key }, wrapBlockChildren(renderChildren(node.children, { ...context, inBlockquote: true }).filter(child => child !== null), true)));
        case 'thematicBreak':
            return element("hr", { key: key });
        case 'break':
            return element(Fragment, { key: key },
                element("br", null),
                '\n');
        case 'strong':
            return element("strong", { key: key }, renderChildren(node.children, context));
        case 'emphasis':
            return element("em", { key: key }, renderChildren(node.children, context));
        case 'delete':
            return element("del", { key: key }, renderChildren(node.children, context));
        case 'inlineCode': {
            const value = node.value.replace(/\r?\n|\r/g, ' ');
            const href = inlineCodeHttpUrl(value);
            if (href !== undefined)
                return element("code", { key: key }, renderSafeLink(href, [value], 'link'));
            const mention = context.inLink === true ? undefined : context.fileMentions?.resolve(value);
            if (mention !== undefined) {
                return (element("code", { key: key },
                    element("button", { type: "button", className: css.fileMention, title: mention.title, "aria-label": mention.label, onClick: mention.open, ...mention.contextMenuProps },
                        element(LinkIconMedium, { kind: classifyLinkPath(value), className: css.linkIcon }),
                        value)));
            }
            return element("code", { key: key }, value);
        }
        case 'html':
            return context.omitHtml ? null : node.value;
        case 'code':
            return renderCode(node, key, context);
        case 'math':
            return element(Fragment, { key: key }, renderTexToReact(node.value, true));
        case 'inlineMath':
            return element(Fragment, { key: key }, renderTexToReact(node.value, false));
        case 'list':
            return renderList(node, key, context);
        case 'listItem':
            return renderListItem(node, listItemLoose(node), key, context);
        case 'table':
            return renderTable(node, key, context);
        case 'link':
            return renderAnchor(node.url, renderChildren(node.children, { ...context, inLink: true }), key, !anchorWrapsOnlyImages(node.children), context.streaming);
        case 'linkReference':
            return renderLinkReference(node, key, context);
        case 'image':
            return renderImage(node.url, node.alt ?? '', key, context);
        case 'imageReference':
            return renderImageReference(node, key, context);
        case 'footnoteReference':
            return renderFootnoteReference(node, key, context);
        case 'definition':
        case 'footnoteDefinition':
            return null;
        default:
            return null;
    }
}
function renderCode(node, key, context) {
    const language = node.lang ?? undefined;
    if (node.value === '') {
        return (element("pre", { key: key },
            element("code", { className: language === undefined ? undefined : `language-${language}` })));
    }
    const lang = language === undefined ? undefined : /^[\w-]+/.exec(language)?.[0];
    if (lang === undefined) {
        return element(FenceCodeBlock, { key: key, code: node.value, streaming: context.streaming, labels: context.labels.code });
    }
    return (element(MarkdownFenceSeat, { key: key, lang: lang, meta: node.meta ?? undefined, code: node.value, streaming: context.streaming, labels: context.labels.code }));
}
const MarkdownFenceSeat = mounted(({ lang, meta, code, streaming, labels }, readDelegate) => {
    return ({ lang, meta, code, streaming, labels }) => {
        const { renderCode } = readDelegate();
        if (renderCode !== undefined) {
            return element("div", { className: css.fenceSeat }, renderCode({ lang: lang.toLowerCase(), code, streaming, meta }));
        }
        if (!streaming && lang === 'math')
            return element(FenceMathBlock, { code: code });
        return element(FenceCodeBlock, { lang: lang, code: code, streaming: streaming, labels: labels });
    };
});
function listLoose(list) {
    return (list.spread ?? false) || list.children.some(listItemLoose);
}
function listItemLoose(item) {
    return item.spread ?? item.children.length > 1;
}
function renderList(node, key, context) {
    const loose = listLoose(node);
    const properties = {};
    if (typeof node.start === 'number' && node.start !== 1)
        properties.start = node.start;
    if (node.children.some(item => typeof item.checked === 'boolean')) {
        properties.className = 'contains-task-list';
    }
    return createElement(node.ordered === true ? 'ol' : 'ul', { key, ...properties }, ...node.children.map((item, index) => renderListItem(item, loose, index, context)));
}
function renderListItem(item, loose, key, context) {
    const entries = renderBlockEntries(item.children, context);
    const task = typeof item.checked === 'boolean';
    if (task) {
        const checkbox = element("input", { key: "task-checkbox", type: "checkbox", checked: item.checked === true, disabled: true });
        const head = entries[0];
        if (head !== undefined && 'paragraph' in head) {
            head.paragraph = head.paragraph.length > 0 ? [checkbox, ' ', ...head.paragraph] : [checkbox];
        }
        else {
            entries.unshift({ paragraph: [checkbox] });
        }
    }
    const parts = [];
    for (const [index, entry] of entries.entries()) {
        const isParagraph = 'paragraph' in entry;
        if (loose || index !== 0 || !isParagraph)
            parts.push('\n');
        if (!isParagraph)
            parts.push(entry.element);
        else if (loose)
            parts.push(element("p", { key: `p-${index}` }, entry.paragraph));
        else
            parts.push(element(Fragment, { key: `p-${index}` }, entry.paragraph));
    }
    const tail = entries[entries.length - 1];
    if (tail !== undefined && (loose || !('paragraph' in tail)))
        parts.push('\n');
    return (element("li", { key: key, className: task ? 'task-list-item' : undefined }, parts));
}
function renderTable(node, key, context) {
    const align = node.align ?? null;
    const [headRow, ...bodyRows] = node.children;
    const columns = align === null ? headRow?.children.length ?? 0 : align.length;
    const wide = columns >= 4 && context.inBlockquote !== true;
    return (element("div", { key: key, className: clsx(css.tableScroll, wide ? 'md-table-wide' : css.tableFill), tabIndex: wide ? 0 : undefined },
        element("table", null,
            headRow !== undefined && element("thead", null, renderTableRow(headRow, 'th', align, 0, context)),
            bodyRows.length > 0 && (element("tbody", null, bodyRows.map((row, index) => renderTableRow(row, 'td', align, index + 1, context)))))));
}
function renderTableRow(row, cellTag, align, key, context) {
    const length = align === null ? row.children.length : align.length;
    const cells = [];
    for (let index = 0; index < length; index++) {
        const cell = row.children[index];
        const alignValue = align?.[index];
        cells.push(createElement(cellTag, { key: index, style: alignValue == null ? undefined : { textAlign: alignValue } }, ...(cell === undefined ? [] : renderChildren(cell.children, context))));
    }
    return element("tr", { key: key }, cells);
}
function anchorWrapsOnlyImages(children) {
    return children.length > 0 && children.every(child => child.type === 'image' || child.type === 'imageReference');
}
function renderSafeLink(href, children, key, glyph = true) {
    const safeHref = sanitizeUrl(href);
    if (safeHref === '')
        return element(Fragment, { key: key }, children);
    return element(MarkdownAnchor, { key: key, href: safeHref, glyph: glyph }, children);
}
const MarkdownAnchor = mounted(({ href, glyph, children }, readDelegate) => {
    return ({ href, glyph, children }) => {
        const { openExternalLink, getTriggerProps } = readDelegate();
        const external = ['http:', 'https:'].includes(new URL(href).protocol);
        const open = external ? openExternalLink : undefined;
        return (element("a", { href: href, ...external ? getTriggerProps?.({ kind: 'url', url: href }) : {}, ...(external ? { target: '_blank', rel: 'noopener noreferrer' } : {}), onClick: open === undefined ? undefined : (event) => {
                if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey)
                    return;
                event.preventDefault();
                open(href);
            } },
            glyph && element(LinkIconMedium, { kind: "url", href: href, className: css.linkIcon }),
            children));
    };
});
function renderAnchor(url, children, key, glyph = true, streaming = false) {
    const file = parseFileLink(url);
    if (file !== undefined) {
        if (streaming)
            return element(Fragment, { key: key }, children);
        return element(MarkdownFileLink, { key: key, file: file, glyph: glyph }, children);
    }
    return renderSafeLink(normalizeUri(url), children, key, glyph);
}
const MarkdownFileLink = mounted(({ file, glyph, children }, readDelegate) => {
    const seat1 = stateCell(nextImageLoad);
    return ({ file, glyph, children }) => {
        const { openFile, fileImages, getTriggerProps } = readDelegate();
        const [load] = seat1.read();
        if (openFile === undefined)
            return element(Fragment, null, children);
        const preview = glyph && classifyLinkPath(file.path) === 'image' ? fileImages : undefined;
        const resolved = preview?.resolve(file.path);
        const src = resolved === undefined ? sessionHoverSource(preview, file.path) : freshImageUrl(resolved, load);
        const anchor = (element("button", { type: "button", className: clsx(css.fileMention, css.fileLink), title: src === undefined ? file.path : undefined, ...getTriggerProps?.({ kind: 'file', ...file }), onClick: () => { openFile(file.path, file.line === undefined ? undefined : { line: file.line }); } },
            glyph && element(LinkIconMedium, { kind: classifyLinkPath(file.path), className: css.linkIcon }),
            children));
        if (src === undefined || preview === undefined)
            return anchor;
        return element(HoverCard, { inline: true, anchor: anchor, content: element(Fragment, null,
                element(ImagePreview, { src: src, alt: file.path, loadingLabel: preview.labels.loading, failedLabel: preview.labels.failed }),
                element("span", { className: css.previewName }, file.path.split(/[\\/]/u).pop())) });
    };
});
function inlineCodeHttpUrl(value) {
    if (value.trim() !== value)
        return undefined;
    try {
        const protocol = new URL(value).protocol;
        return protocol === 'http:' || protocol === 'https:' ? value : undefined;
    }
    catch {
        return undefined;
    }
}
function renderImage(url, alt, key, context) {
    return element(MarkdownImage, { key: `${key}:${url}`, destination: url, alt: alt, pathImages: context.pathImages, streaming: context.streaming, inLink: context.inLink === true });
}
const MarkdownImage = mounted(({ destination, alt, pathImages, streaming, inLink }, readDelegate) => {
    const seat1 = stateCell(nextImageLoad);
    return ({ destination, alt, pathImages, streaming, inLink }) => {
        const { fileImages } = readDelegate();
        const [load] = seat1.read();
        const file = streaming ? undefined : parseFileLink(destination);
        const resolved = file === undefined ? undefined : fileImages?.resolve(file.path);
        const src = resolved === undefined ? imageSource(destination, pathImages, load) ?? (file !== undefined && pathImages === undefined ? sessionHoverSource(fileImages, file.path) : undefined) : freshImageUrl(resolved, load);
        if (src === undefined)
            return element("span", { className: css.imageAlt }, alt);
        return element(LoadedMarkdownImage, { key: src, src: src, alt: alt, destination: destination, preview: inLink ? undefined : fileImages });
    };
});
const LoadedMarkdownImage = mounted(({ src, alt, destination, preview, original, onSourceError }, readDelegate) => {
    const seat1 = stateCell(false);
    const seat2 = stateCell(false);
    const seat3 = memoCell();
    return ({ src, alt, destination, preview, original, onSourceError }) => {
        const { getTriggerProps } = readDelegate();
        const [failed, setFailed] = seat1.read();
        const [open, setOpen] = seat2.read();
        const close = seat3([], () => () => { setOpen(false); });
        if (failed)
            return element("span", { className: css.imageAlt },
                preview === undefined ? '' : `${preview.labels.failed} · `,
                alt || destination);
        const file = parseFileLink(destination);
        const contextMenuProps = getTriggerProps?.({ kind: 'image', url: src, ...(file === undefined ? {} : { path: file.path }) });
        const imageProps = { className: css.image, src, alt, onError: () => { setFailed(true); onSourceError?.(); },
            loading: 'lazy', decoding: 'async', referrerPolicy: 'no-referrer' };
        if (preview === undefined)
            return element("img", { ...imageProps, ...contextMenuProps });
        const localFileName = file?.path.split(/[\\/]/u).at(-1);
        const urlFileName = destination.split('/').at(-1)?.split(/[?#]/u)[0];
        const exportName = localFileName || urlFileName || 'image';
        const img = element(DraggableImage, { fileDrag: preview.fileDrag, ...imageProps, original, resourceAddress: file === undefined ? undefined : preview.resourceAddress?.(file.path), name: exportName });
        return element(Fragment, null,
            element("button", { type: "button", className: css.imageButton, title: preview.labels.open, ...contextMenuProps, "aria-label": alt ? `${preview.labels.open}: ${alt}` : preview.labels.open, onClick: () => { setOpen(true); } }, img),
            open && element(ImageLightbox, { src: src, alt: alt, labels: preview.labels, onClose: close, contextMenuProps: contextMenuProps }));
    };
});
function referenceSuffix(node) {
    if (node.referenceType === 'collapsed')
        return '][]';
    if (node.referenceType === 'full')
        return `][${node.label ?? node.identifier}]`;
    return ']';
}
function renderLinkReference(node, key, context) {
    const definition = context.targets.definitions.get(node.identifier.toUpperCase());
    if (definition === undefined) {
        return element(Fragment, { key: key },
            '[',
            renderChildren(node.children, context),
            referenceSuffix(node));
    }
    const rendered = renderChildren(node.children, { ...context, inLink: true });
    return renderAnchor(definition.url, rendered, key, !anchorWrapsOnlyImages(node.children), context.streaming);
}
function renderImageReference(node, key, context) {
    const definition = context.targets.definitions.get(node.identifier.toUpperCase());
    if (definition === undefined)
        return `![${node.alt ?? ''}${referenceSuffix(node)}`;
    return renderImage(definition.url, node.alt ?? '', key, context);
}
function renderFootnoteReference(node, key, context) {
    const id = node.identifier.toUpperCase();
    const seen = context.footnoteCounts.get(id);
    if (seen === undefined)
        context.footnoteOrder.push(id);
    context.footnoteCounts.set(id, (seen ?? 0) + 1);
    return element("sup", { key: key }, String(context.footnoteOrder.indexOf(id) + 1));
}
export function renderFootnoteSection(context) {
    const items = [];
    for (const id of context.footnoteOrder) {
        const definition = context.targets.footnotes.get(id);
        if (definition === undefined)
            continue;
        const count = context.footnoteCounts.get(id) ?? 0;
        const backrefs = [];
        for (let reference = 1; reference <= count; reference++) {
            if (backrefs.length > 0)
                backrefs.push(' ');
            backrefs.push('↩');
            if (reference > 1)
                backrefs.push(element("sup", { key: `re-${reference}` }, String(reference)));
        }
        const entries = renderBlockEntries(definition.children, context);
        const tail = entries[entries.length - 1];
        const body = entries.map((entry, index) => ('paragraph' in entry
            ? (element("p", { key: `p-${index}` },
                entry.paragraph,
                entry === tail && element(Fragment, null,
                    ' ',
                    backrefs)))
            : entry.element));
        if (tail === undefined || !('paragraph' in tail))
            body.push(...backrefs);
        items.push(element("li", { key: id, id: `user-content-fn-${normalizeUri(id.toLowerCase())}` }, wrapBlockChildren(body, true)));
    }
    if (items.length === 0)
        return null;
    return (element("section", { key: "footnotes", "data-footnotes": true, className: "footnotes" },
        element("h2", { id: "footnote-label", className: "sr-only" }, context.labels.footnotes),
        element("ol", null, items)));
}
