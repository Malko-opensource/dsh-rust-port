import { element, mounted, memoCell } from "../elements.svelte.js";
import clsx from "clsx";
import { copyKatexAsTex } from "../../ported/packages/client/ui-primitives/src/client/markdown/copy-tex.ts";
import { IncrementalMarkdownParser } from "../../client-modules/packages/client/ui-primitives/src/client/markdown/incremental.js";
import { parseGfm, parseGfmWithMath } from "./parse.js";
import { collectReferenceTargets, createReferenceTargets, renderBlocks, renderFootnoteSection, wrapBlockChildren, } from "./render.js";
import "katex/dist/katex.min.css";
import css from "../../ported/packages/client/ui-primitives/src/client/markdown/MarkdownText.module.css";
function renderSettled(text, labels, fileMentions, pathImages, omitHtml) {
    const root = parseGfmWithMath(text);
    const targets = createReferenceTargets();
    collectReferenceTargets(root.children, targets);
    const context = {
        streaming: false,
        labels,
        fileMentions,
        pathImages,
        omitHtml,
        targets,
        footnoteOrder: [],
        footnoteCounts: new Map(),
    };
    const blocks = wrapBlockChildren(renderBlocks(root.children.map((node, index) => ({
        node,
        key: node.position?.start.offset ?? -(index + 1),
    })), context), false);
    const section = renderFootnoteSection(context);
    return section === null ? blocks : [...blocks, '\n', section];
}
class StreamingRenderer {
    labels;
    omitHtml;
    parser = new IncrementalMarkdownParser(parseGfm);
    generation = -1;
    frozenCount = 0;
    frozenElements = [];
    frozenTargets = createReferenceTargets();
    frozenFootnoteOrder = [];
    frozenFootnoteCounts = new Map();
    lastText = null;
    lastRendered = [];
    constructor(labels, omitHtml) {
        this.labels = labels;
        this.omitHtml = omitHtml;
    }
    render(text) {
        if (text === this.lastText)
            return this.lastRendered;
        const { frozen, tail, generation } = this.parser.update(text);
        if (generation !== this.generation) {
            this.generation = generation;
            this.frozenCount = 0;
            this.frozenElements = [];
            this.frozenTargets = createReferenceTargets();
            this.frozenFootnoteOrder = [];
            this.frozenFootnoteCounts = new Map();
        }
        const newlyFrozen = frozen.slice(this.frozenCount);
        collectReferenceTargets(newlyFrozen.map(block => block.node), this.frozenTargets);
        const frameTargets = {
            definitions: new Map(this.frozenTargets.definitions),
            footnotes: new Map(this.frozenTargets.footnotes),
        };
        collectReferenceTargets(tail.map(block => block.node), frameTargets);
        if (newlyFrozen.length > 0) {
            const frozenContext = {
                streaming: true,
                labels: this.labels,
                fileMentions: undefined,
                pathImages: undefined,
                omitHtml: this.omitHtml,
                targets: frameTargets,
                footnoteOrder: this.frozenFootnoteOrder,
                footnoteCounts: this.frozenFootnoteCounts,
            };
            const batch = [...this.frozenElements];
            for (const element of renderBlocks(newlyFrozen, frozenContext)) {
                if (batch.length > 0)
                    batch.push('\n');
                batch.push(element);
            }
            this.frozenElements = batch;
            this.frozenCount = frozen.length;
        }
        const tailContext = {
            streaming: true,
            labels: this.labels,
            fileMentions: undefined,
            pathImages: undefined,
            omitHtml: this.omitHtml,
            targets: frameTargets,
            footnoteOrder: [...this.frozenFootnoteOrder],
            footnoteCounts: new Map(this.frozenFootnoteCounts),
        };
        const children = [...this.frozenElements];
        for (const element of renderBlocks(tail, tailContext)) {
            if (children.length > 0)
                children.push('\n');
            children.push(element);
        }
        const section = renderFootnoteSection(tailContext);
        if (section !== null)
            children.push('\n', section);
        this.lastText = text;
        this.lastRendered = children;
        return this.lastRendered;
    }
}
export const MarkdownText = mounted(({ text, streaming = false, labels, fileMentions, pathImages, variant = 'body', omitHtml = false, textInteractionSource = false, }, readDelegate) => {
    const seat0 = { current: null };
    const seat1 = { current: labels };
    const seat2 = memoCell();
    return ({ text, streaming = false, labels, fileMentions, pathImages, variant = 'body', omitHtml = false, textInteractionSource = false, }) => {
        const streamRef = seat0;
        const streamLabelsRef = seat1;
        const children = seat2([text, streaming, labels, fileMentions, pathImages, omitHtml], () => {
            if (!streaming) {
                streamRef.current = null;
                return renderSettled(text, labels, fileMentions, pathImages, omitHtml);
            }
            if (streamRef.current === null || streamLabelsRef.current !== labels || streamRef.current.omitHtml !== omitHtml) {
                streamRef.current = new StreamingRenderer(labels, omitHtml);
                streamLabelsRef.current = labels;
            }
            return streamRef.current.render(text);
        });
        return element("div", { className: clsx(css.markdown, variant === 'compact' && css.compact), "data-text-interaction-source": textInteractionSource ? '' : undefined, "data-markdown-variant": variant === 'compact' ? variant : undefined, onCopy: (event) => { copyKatexAsTex(event, event.currentTarget); } }, children);
    };
});
