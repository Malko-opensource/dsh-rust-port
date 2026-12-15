import { element, widgetNames } from "../elements.svelte.js";
const { IconCheckOutlineRegular, IconCopyOutlineRegular, IconNowrapFillRegular, IconWrapFillRegular } = widgetNames;
const Tooltip = widgetNames.Tooltip;
import { supportsHighlighting } from "./highlight.js";
import css from "../../ported/packages/client/ui-primitives/src/client/CodeCard.module.css";
export function CodeToolbar({ lang, title, status, labels, copyLabel, copiedLabel, copied, wrapped, onCopy, onWrap }) {
    const wrapLabel = wrapped ? labels.unwrapLabel : labels.wrapLabel;
    const clipboardLabel = copied ? copiedLabel : copyLabel;
    return (element("div", { className: css.header, "data-code-block-banner": true },
        element("div", { className: css.heading },
            element("span", { className: css.language }, supportsHighlighting(lang) ? lang : labels.codeLabel),
            title !== undefined && element("span", { className: css.title, title: title }, title)),
        element("div", { className: css.actions },
            status !== undefined && element("span", { className: css.status }, status),
            onWrap !== undefined && element(Tooltip, { label: wrapLabel, side: "top", portal: true },
                element("button", { type: "button", className: css.action, "aria-label": labels.wrapLabel, "aria-pressed": wrapped, onClick: onWrap }, wrapped ? element(IconNowrapFillRegular, { size: 14 }) : element(IconWrapFillRegular, { size: 14 }))),
            onCopy !== undefined && element(Tooltip, { label: clipboardLabel, side: "top", portal: true },
                element("button", { type: "button", className: css.action, "aria-label": clipboardLabel, onClick: onCopy }, copied ? element(IconCheckOutlineRegular, { size: 14 }) : element(IconCopyOutlineRegular, { size: 14 }))))));
}
