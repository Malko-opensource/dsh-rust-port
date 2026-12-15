import { element, widgetNames } from "../elements.svelte.js";
const StateDot = widgetNames.StateDot;
import css from "../../ported/packages/client/ui-chat/src/client/chat/MessageItem.module.css";
function failureMessage(message, code, t) {
    if (code === 'ACCOUNT_SIGNED_OUT')
        return t('message.failure.accountSignedOut');
    if (code === 'INTERRUPTED')
        return t('message.failure.interrupted');
    if (code === 'ACCOUNT_SIGN_IN_REQUIRED')
        return t('message.failure.accountSignInRequired');
    if (code === 'QUOTA' || code === 'ACCOUNT_QUOTA')
        return t('message.failure.quota');
    return code === 'AUTH' ? t('message.failure.auth') : message;
}
function TurnErrorItem({ node, t }) {
    return (element("div", { className: css.turnErrorRow, role: "status" },
        element(StateDot, { state: "error", className: css.turnErrorDot }),
        element("div", { className: css.turnErrorCopy },
            element("span", { className: css.turnErrorTitle }, node.code === 'ACCOUNT_SIGNED_OUT' || node.code === 'INTERRUPTED' ? t('message.taskStopped') : t('message.turnError')),
            element("span", { className: css.turnErrorMessage }, failureMessage(node.message, node.code, t))),
        node.code !== undefined && node.code !== 'INTERRUPTED' && element("code", { className: css.turnErrorCode }, node.code)));
}
function TurnMaxTokensItem({ t }) {
    return (element("div", { className: css.turnErrorRow, role: "status" },
        element(StateDot, { state: "warning", className: css.turnErrorDot }),
        element("div", { className: css.turnErrorCopy },
            element("span", { className: css.maxTokensTitle }, t('message.maxTokens')),
            element("span", { className: css.turnErrorMessage }, t('message.maxTokens.hint')))));
}
export function TurnErrorNodeView({ node, t }) {
    return element(TurnErrorItem, { node: node.data, t: t });
}
export function TurnMaxTokensNodeView({ t }) {
    return element(TurnMaxTokensItem, { t: t });
}

export { failureMessage };
