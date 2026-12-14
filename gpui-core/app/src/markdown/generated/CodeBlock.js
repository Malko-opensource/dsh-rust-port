import {externalSnapshot} from "../../external-snapshot.svelte.js";
import { element, Fragment, mounted, memoCell, stateCell, highlightedCode } from "../elements.svelte.js";
import clsx from "clsx";
import { writeClipboard } from "../../ported/packages/client/ui-primitives/src/client/clipboard.ts";
import { CodeToolbar } from "./CodeToolbar.js";
import { diffFenceTokens, isDiffContent, isDiffFenceLanguage, parseDiffFence, } from "./diff-fence.js";
import { StreamingHighlightSession, grammarLoadCount, highlightToHtml, subscribeGrammarLoaded, } from "./highlight.js";
import { viewportReader } from './useViewportHighlighting.js';
import css from "../../ported/packages/client/ui-primitives/src/client/markdown/CodeBlock.module.css";
const SHIKI_PRE_PROPS = {
    className: 'shiki css-variables',
    style: { backgroundColor: 'var(--shiki-background)', color: 'var(--shiki-foreground)' },
    tabIndex: 0,
};
const STREAMING_LINE_GROUP_SIZE = 32;
const DIFF_ROW_CLASS = {
    add: css.diffAdd,
    del: css.diffDel,
    hunk: css.diffHunk,
    meta: css.diffMeta,
    context: css.diffContext,
};
function renderDiffRow(row, index, tokens) {
    const kindClass = DIFF_ROW_CLASS[row.kind];
    return (element(Fragment, { key: index },
        index > 0 && '\n',
        element("span", { className: clsx('line', css.diffLine, kindClass) }, isDiffContent(row)
            ? element(Fragment, null,
                element("span", { className: css.diffMarker }, row.marker),
                tokens === undefined
                    ? row.body
                    : tokens.map((span, spanIndex) => element("span", { key: spanIndex, style: span.style }, span.text)))
            : row.raw)));
}
function renderLine(line, index) {
    return (element(Fragment, { key: index },
        index > 0 && '\n',
        element("span", { className: "line" }, line.map((span, spanIndex) => element("span", { key: spanIndex, style: span.style }, span.text)))));
}
export const CodeBlock = mounted(({ code, lang, diff, streaming, className, contentRef, lineNumbers = false, showHeader = true, copyLabel, copiedLabel, toolbarLabels, wrap, }, readDelegate) => {
    const seat0 = memoCell();
    const seat1 = { current: null };
    const seat2 = viewportReader();
    const seat3 = externalSnapshot();
    const seat4 = memoCell();
    const seat5 = { current: null };
    const seat6 = { current: null };
    const seat7 = { current: false };
    const seat8 = memoCell();
    const seat9 = memoCell();
    const seat10 = stateCell(false);
    const seat11 = stateCell(true);
    const seat12 = memoCell();
    return ({ code, lang, diff, streaming, className, contentRef, lineNumbers = false, showHeader = true, copyLabel, copiedLabel, toolbarLabels, wrap, }, subscriptionFrame) => {
        const trimmed = code.endsWith('\n') ? code.slice(0, -1) : code;
        const diffRows = seat0([trimmed, lang, diff], () => ((diff ?? isDiffFenceLanguage(lang)) ? parseDiffFence(trimmed) : undefined));
        const sourceLines = lineNumbers ? trimmed.split('\n') : undefined;
        const rootRef = seat1;
        const highlighting = seat2(rootRef, diffRows === undefined ? lang : 'diff');
        const loaded = seat3.read(subscriptionFrame, subscribeGrammarLoaded, grammarLoadCount, grammarLoadCount);
        const diffTokens = seat4([diffRows, highlighting, loaded], () => (diffRows === undefined || !highlighting ? undefined : diffFenceTokens(diffRows)));
        const sessionRef = seat5;
        const lineCacheRef = seat6;
        const settledRef = seat7;
        const streamedBody = seat8([streaming, highlighting, diffRows, trimmed, lang, loaded], () => {
            if (!highlighting || diffRows !== undefined) {
                sessionRef.current = null;
                lineCacheRef.current = null;
                settledRef.current = false;
                return undefined;
            }
            if (streaming !== true) {
                const previous = lineCacheRef.current;
                if (previous !== null && previous.code === trimmed && previous.lang === lang) {
                    settledRef.current = true;
                    return previous.body;
                }
                sessionRef.current = null;
                lineCacheRef.current = null;
                settledRef.current = true;
                return undefined;
            }
            if (settledRef.current) {
                sessionRef.current = null;
                lineCacheRef.current = null;
                settledRef.current = false;
            }
            sessionRef.current ??= new StreamingHighlightSession();
            const frame = sessionRef.current.updateFrame(trimmed, lang);
            if (frame === undefined) {
                lineCacheRef.current = null;
                return undefined;
            }
            const previous = lineCacheRef.current;
            if (previous?.frame === frame && previous.code === trimmed && previous.lang === lang) {
                return previous.body;
            }
            const sameGeneration = previous?.generation === frame.generation;
            const groups = sameGeneration ? [...previous.groups] : [];
            let pending = sameGeneration ? [...previous.pending] : [];
            let nextLine = sameGeneration ? previous.nextLine : 0;
            for (const line of frame.appended) {
                pending.push(renderLine(line, nextLine));
                nextLine += 1;
                if (pending.length !== STREAMING_LINE_GROUP_SIZE)
                    continue;
                const start = nextLine - pending.length;
                groups.push(element(Fragment, { key: start }, pending));
                pending = [];
            }
            const tail = frame.tail.map((line, index) => renderLine(line, nextLine + index));
            const tailGroup = element(Fragment, { key: nextLine - pending.length }, [...pending, ...tail]);
            const body = element("pre", { ...SHIKI_PRE_PROPS },
                element("code", null,
                    groups,
                    tailGroup));
            lineCacheRef.current = {
                code: trimmed, lang, generation: frame.generation, frame, groups, pending, nextLine, body,
            };
            return body;
        });
        const html = seat9([diffRows, streaming, highlighting, streamedBody, trimmed, lang, loaded], () => (diffRows === undefined && highlighting && streaming !== true && streamedBody === undefined
            ? highlightToHtml(trimmed, lang)
            : undefined));
        const [copied, setCopied] = seat10.read();
        const [localWrapped, setWrapped] = seat11.read();
        const wrapped = wrap ?? localWrapped;
        const onCopy = seat12([copied, trimmed], () => () => {
            if (copied)
                return;
            const text = rootRef.current?.querySelector('pre')?.textContent ?? trimmed;
            void writeClipboard(text).then((ok) => {
                if (!ok)
                    return;
                setCopied(true);
                window.setTimeout(() => { setCopied(false); }, 1000);
            });
        });
        const body = diffRows !== undefined
            ? (element("pre", { className: css.plain },
                element("code", null, diffRows.rows.map((row, index) => renderDiffRow(row, index, diffTokens?.get(index))))))
            : streamedBody !== undefined
                ? streamedBody
                : html === undefined
                    ? (element("pre", { className: css.plain },
                        element("code", null, sourceLines === undefined ? trimmed : sourceLines.map((line, index) => (element(Fragment, { key: index },
                            index > 0 && '\n',
                            element("span", { className: "line" }, line)))))))
                    : (highlightedCode(html));
        return (element("div", { ref: rootRef, className: clsx(css.block, 'md-code-block', lineNumbers && css.numbered, diffRows !== undefined && !lineNumbers && css.diffFence, toolbarLabels !== undefined && css.card, className), "data-line-numbers": lineNumbers || undefined, "data-code-wrap": toolbarLabels === undefined ? undefined : wrapped, style: sourceLines === undefined ? undefined : {
                '--dsl-code-block-line-number-width': `${Math.max(2, String(sourceLines.length).length)}ch`,
            } },
            showHeader && element("div", { className: css.bannerWrap }, toolbarLabels !== undefined ? element(CodeToolbar, { lang: lang, labels: toolbarLabels, copyLabel: copyLabel, copiedLabel: copiedLabel, copied: copied, wrapped: wrapped, onCopy: onCopy, onWrap: wrap === undefined ? () => { setWrapped(value => !value); } : undefined }) : element("div", { className: css.banner, "data-code-block-banner": true },
                element("div", { className: css.infostring, "data-text-interaction-exclude": "" }, lang ?? ''),
                element("div", { className: css.action },
                    element("button", { type: "button", className: css.copyButton, onClick: onCopy }, copied ? copiedLabel : copyLabel)))),
            element("div", { ref: contentRef, className: css.content, "data-code-block-content": true }, body)));
    };
}, true);
