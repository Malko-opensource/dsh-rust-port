import { element, Fragment, mounted, stateCell, widgetNames } from "../elements.svelte.js";
const DisclosureRow = widgetNames.DisclosureRow;
const IconBrowseOutlineRegular = widgetNames.IconBrowseOutlineRegular;
const IconContextInjectionOutlineRegular = widgetNames.IconContextInjectionOutlineRegular;
const ReferenceIconRegular = widgetNames.ReferenceIconRegular;
import { contextBody } from "./ContextBody.js";
import css from "../../ported/packages/client/ui-chat/src/client/chat/ContextInjectionRow.module.css";
export const ContextInjectionRow = mounted(({ content, source, producer, form, t }, readDelegate) => {
    const seat0 = stateCell(false);
    return ({ content, source, producer, form, t }) => {
        const [open, setOpen] = seat0.read();
        const { rendered, summary, body } = contextBody(form, { content, source, t });
        const toolBlocks = content.length > 0
            && content.every(block => block.type === 'tool-addition' || block.type === 'tool-removal')
            ? content : undefined;
        const added = toolBlocks?.flatMap(block => block.type === 'tool-addition' ? [block.toolName] : []) ?? [];
        const removed = toolBlocks?.flatMap(block => block.type === 'tool-removal' ? [block.toolName] : []) ?? [];
        const single = toolBlocks?.length === 1 ? toolBlocks[0] : undefined;
        const toolSummary = toolBlocks === undefined || single !== undefined ? null
            : added.length > 0 && removed.length > 0
                ? t('message.toolsChanged', { added: added.length, removed: removed.length })
                : added.length > 0
                    ? t('message.toolsAddedCount', { count: added.length })
                    : t('message.toolsRemovedCount', { count: removed.length });
        return (element(DisclosureRow, { className: css.root, icon: toolBlocks !== undefined ? element(IconBrowseOutlineRegular, { size: 14 }) : producer.role === 'recall'
                ? element("span", { "data-context-recall-icon": true },
                    element(ReferenceIconRegular, { kind: "session" }))
                : element(IconContextInjectionOutlineRegular, { size: 14 }), chevronClassName: css.chevron, title: single !== undefined ? t(single.type === 'tool-addition' ? 'message.toolAdded' : 'message.toolRemoved', { name: single.toolName }) : t(toolBlocks !== undefined ? 'message.toolsUpdated' : producer.role === 'recall' ? 'message.contextRecall' : 'message.contextInjection'), collapsedContent: toolSummary !== null ? (element(Fragment, null,
                element("span", { className: css.sep, "aria-hidden": true }),
                element("span", { className: css.summary }, toolSummary))) : toolBlocks !== undefined || producer.label === null ? undefined : (element(Fragment, null,
                element("span", { className: css.sep, "aria-hidden": true }),
                element("span", { className: css.source, "data-context-source": true }, producer.label),
                summary !== null && (element(Fragment, null,
                    element("span", { className: css.sep, "aria-hidden": true }),
                    element("span", { className: css.summary, "data-context-summary": true }, summary))))), keepContentWhenOpen: true, open: open && single === undefined, expandable: single === undefined, expandOnRowClick: true, onToggle: () => { setOpen(value => !value); } },
            element("div", { className: css.body, "data-context-injection-body": true, "data-context-form": rendered ?? undefined }, toolBlocks === undefined ? body : (element("div", { className: css.toolChanges },
                added.length > 0 && element("div", null, t('message.toolsAdded', { names: added.join(', ') })),
                removed.length > 0 && element("div", null, t('message.toolsRemoved', { names: removed.join(', ') })))))));
    };
});
