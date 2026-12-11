import { element, Fragment } from "../elements.svelte.js";
import { CodeBlock } from "./CodeBlock.js";
import { renderTexToReact } from "./katex.js";
export function FenceCodeBlock({ lang, code, streaming, labels, diff }) {
    return (element(CodeBlock, { code: `${code}\n`, lang: lang, streaming: streaming, diff: diff, copyLabel: labels.copyLabel, copiedLabel: labels.copiedLabel, toolbarLabels: labels.toolbarLabels }));
}
export function FenceMathBlock({ code }) {
    return element(Fragment, null, renderTexToReact(`${code}\n`, true));
}
