import {externalSnapshot} from "../../external-snapshot.svelte.js";
import { element, mounted, memoCell, stateCell, widgetNames } from "../elements.svelte.js";
import clsx from "clsx";
const FoldToggle = widgetNames.FoldToggle;
import { writeClipboard } from "../../ported/packages/client/ui-primitives/src/client/clipboard.ts";
import { CodeToolbar } from "./CodeToolbar.js";
import cardCss from "../../ported/packages/client/ui-primitives/src/client/CodeCard.module.css";
import { grammarLoadCount, highlightLines, subscribeGrammarLoaded, } from "./highlight.js";
import { viewportReader } from './useViewportHighlighting.js';
import css from "../../ported/packages/client/ui-primitives/src/client/ReadBlock.module.css";
export const DEFAULT_READ_MAX_LINES = 16;
function renderSpans(spans) {
    return spans.map((span, index) => element("span", { key: index, style: span.style }, span.text));
}
export const ReadBlock = mounted(({ label, labels, lines, totalLines, lang, maxLines = DEFAULT_READ_MAX_LINES, className, }, readDelegate) => {
    const seat0 = { current: null };
    const seat1 = viewportReader();
    const seat2 = memoCell();
    const seat3 = externalSnapshot();
    const seat4 = memoCell();
    const seat5 = stateCell(false);
    const seat6 = stateCell(false);
    const seat7 = stateCell(false);
    const seat8 = memoCell();
    const seat9 = memoCell();
    return ({ label, labels, lines, totalLines, lang, maxLines = DEFAULT_READ_MAX_LINES, className, }, subscriptionFrame) => {
        const rootRef = seat0;
        const highlighting = seat1(rootRef, lang);
        const raw = seat2([lines], () => lines.map(line => line.text).join('\n'));
        const loaded = seat3.read(subscriptionFrame, subscribeGrammarLoaded, grammarLoadCount, grammarLoadCount);
        const highlighted = seat4([highlighting, raw, lang, loaded], () => highlighting ? highlightLines(raw, lang) : undefined);
        const [expanded, setExpanded] = seat5.read();
        const [copied, setCopied] = seat6.read();
        const [wrapped, setWrapped] = seat7.read();
        const onCopy = seat8([copied, raw], () => () => {
            if (copied)
                return;
            void writeClipboard(raw).then((ok) => {
                if (!ok)
                    return;
                setCopied(true);
                window.setTimeout(() => { setCopied(false); }, 1000);
            });
        });
        const onToggle = seat9([], () => () => { setExpanded(value => !value); });
        const hidden = lines.length - maxLines;
        const capped = hidden > 0 && !expanded;
        const headLines = Math.ceil(maxLines / 2);
        const tailLines = maxLines - headLines;
        const windowed = lines.length < totalLines;
        const rows = (slice) => slice.map(([line, spans]) => (element("div", { key: line.number, className: css.line },
            element("span", { className: css.gutter, "aria-hidden": true }, line.number),
            element("span", { className: css.content }, spans === undefined ? line.text : renderSpans(spans)))));
        const gutterDigits = lines.reduce((digits, line) => Math.max(digits, String(line.number).length), 3);
        const gutterStyle = { '--dsl-read-gutter': `${gutterDigits}ch` };
        const paired = lines.map((line, index) => [line, highlighted?.[index]]);
        return (element("div", { ref: rootRef, className: clsx(cardCss.card, css.block, className), "data-read": "", "data-code-wrap": wrapped, style: gutterStyle },
            element(CodeToolbar, { lang: lang, title: label, status: windowed ? labels.window(lines.length, totalLines) : undefined, labels: labels, copyLabel: labels.copy, copiedLabel: labels.copied, copied: copied, wrapped: wrapped, onCopy: lines.length > 0 ? onCopy : undefined, onWrap: () => { setWrapped(value => !value); } }),
            element("div", { className: cardCss.body },
                rows(capped ? paired.slice(0, headLines) : paired),
                hidden > 0 && (element(FoldToggle, { className: css.expand, expanded: expanded, hidden: hidden, labels: labels, onToggle: onToggle })),
                capped && rows(paired.slice(paired.length - tailLines)))));
    };
}, true);
