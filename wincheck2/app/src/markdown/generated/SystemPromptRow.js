import { element, Fragment, mounted, stateCell, widgetNames } from "../elements.svelte.js";
const DisclosureRow = widgetNames.DisclosureRow;
const IconBrowseOutlineRegular = widgetNames.IconBrowseOutlineRegular;
import { OpaqueBody, SystemSectionsBody } from "./ContextBody.js";
import css from "../../ported/packages/client/ui-chat/src/client/chat/ContextInjectionRow.module.css";
export const SystemPromptRow = mounted(({ text, update = false, message, t }, readDelegate) => {
    const seat0 = stateCell(false);
    return ({ text, update = false, message, t }) => {
        const [open, setOpen] = seat0.read();
        const names = message?.changes.map(change => change.name) ?? [];
        const summary = names.length > 2 ? t('message.systemPromptSections', { count: names.length }) : names.join(', ');
        return (element(DisclosureRow, { className: css.root, icon: element(IconBrowseOutlineRegular, { size: 14 }), chevronClassName: css.chevron, title: t(update ? 'message.systemPromptUpdate' : 'message.systemPrompt'), collapsedContent: summary === '' ? undefined : (element(Fragment, null,
                element("span", { className: css.sep, "aria-hidden": true }),
                element("span", { className: css.summary, "data-system-sources": true }, summary))), keepContentWhenOpen: true, open: open, expandable: true, expandOnRowClick: true, onToggle: () => { setOpen(value => !value); } },
            element("div", { className: css.body, "data-system-prompt-body": true }, message === undefined
                ? element(OpaqueBody, { content: [{ type: 'text', text }], source: null, t: t })
                : element(SystemSectionsBody, { message: message, t: t }))));
    };
});
export function SystemPromptNodeView({ node, t, }) {
    return element(SystemPromptRow, { text: node.data.text, update: node.data.update === true, message: node.data.message, t: t });
}
