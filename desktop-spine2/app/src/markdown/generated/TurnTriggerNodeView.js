import { element, mounted, stateCell, svelteControl } from "../elements.svelte.js";
import { IconAgentPresetOutlineRegular as MountedControl_IconAgentPresetOutlineRegular, IconClockOutlineRegular as MountedControl_IconClockOutlineRegular, IconBranchOutlineRegular as MountedControl_IconBranchOutlineRegular, IconChevronDownOutlineRegular as MountedControl_IconChevronDownOutlineRegular, IconContextInjectionOutlineRegular as MountedControl_IconContextInjectionOutlineRegular, IconCordisPluginOutlineRegular as MountedControl_IconCordisPluginOutlineRegular, IconGoalOutlineRegular as MountedControl_IconGoalOutlineRegular, IconGlobeOutlineRegular as MountedControl_IconGlobeOutlineRegular, IconPaperPlaneOutlineRegular as MountedControl_IconPaperPlaneOutlineRegular, IconQueueOutlineRegular as MountedControl_IconQueueOutlineRegular, IconUsersOutlineRegular as MountedControl_IconUsersOutlineRegular, IconPlayOutlineRegular as MountedControl_IconPlayOutlineRegular } from "../../ported/packages/client/ui-primitives/src/client/icons/index.ts";
const IconAgentPresetOutlineRegular = svelteControl(MountedControl_IconAgentPresetOutlineRegular);
const IconClockOutlineRegular = svelteControl(MountedControl_IconClockOutlineRegular);
const IconBranchOutlineRegular = svelteControl(MountedControl_IconBranchOutlineRegular);
const IconChevronDownOutlineRegular = svelteControl(MountedControl_IconChevronDownOutlineRegular);
const IconContextInjectionOutlineRegular = svelteControl(MountedControl_IconContextInjectionOutlineRegular);
const IconCordisPluginOutlineRegular = svelteControl(MountedControl_IconCordisPluginOutlineRegular);
const IconGoalOutlineRegular = svelteControl(MountedControl_IconGoalOutlineRegular);
const IconGlobeOutlineRegular = svelteControl(MountedControl_IconGlobeOutlineRegular);
const IconPaperPlaneOutlineRegular = svelteControl(MountedControl_IconPaperPlaneOutlineRegular);
const IconQueueOutlineRegular = svelteControl(MountedControl_IconQueueOutlineRegular);
const IconUsersOutlineRegular = svelteControl(MountedControl_IconUsersOutlineRegular);
const IconPlayOutlineRegular = svelteControl(MountedControl_IconPlayOutlineRegular);
import { formatMessageClock } from "../../client-modules/packages/client/ui-chat/src/client/chat/message-chrome.js";
import { NoticeBody } from "./ContextBody.js";
import { turnTriggerDetails } from "../../client-modules/packages/client/ui-chat/src/client/chat/turn-trigger.js";
import css from "../../ported/packages/client/ui-chat/src/client/chat/TurnTriggerNodeView.module.css";
const TRIGGER_ICONS = {
    continue: IconPlayOutlineRegular,
    request: IconContextInjectionOutlineRegular,
    goal: IconGoalOutlineRegular,
    agent: IconPaperPlaneOutlineRegular,
    team: IconAgentPresetOutlineRegular,
    subagent: IconUsersOutlineRegular,
    github: IconBranchOutlineRegular,
    webhook: IconGlobeOutlineRegular,
    schedule: IconClockOutlineRegular,
    job: IconQueueOutlineRegular,
    plugin: IconCordisPluginOutlineRegular,
};
export const TurnTriggerNodeView = mounted(({ node, t }, readDelegate, instanceId) => {
    const seat0 = stateCell(false);
    return ({ node, t }) => {
        const [open, setOpen] = seat0.read();
        const bodyId = instanceId;
        const details = turnTriggerDetails(node.data);
        const TriggerIcon = TRIGGER_ICONS[details.icon];
        if (details.compact)
            return (element("div", { className: css.continuation, "data-generation-continuation": true },
                element("span", { className: css.icon, "aria-hidden": true },
                    element(TriggerIcon, { size: 14 })),
                element("span", null, t(details.title))));
        const date = new Date(node.data.time);
        const time = formatMessageClock(node.data.time, t);
        return (element("section", { className: css.root, "data-turn-trigger": true },
            element("button", { className: css.header, type: "button", "aria-expanded": open, "aria-controls": bodyId, onClick: () => { setOpen(!open); } },
                element("span", { className: css.icon, "aria-hidden": true },
                    element(TriggerIcon, { size: 14 })),
                element("span", { className: css.title }, t(details.title)),
                element("time", { className: css.time, dateTime: date.toISOString() }, time),
                element(IconChevronDownOutlineRegular, { size: 12, className: open ? css.openChevron : css.chevron })),
            open && element("div", { id: bodyId, className: css.body },
                element("p", { className: css.explanation }, t('message.trigger.explanation')),
                element("div", { className: css.content },
                    element(NoticeBody, { content: node.data.content, source: node.data.source, t: t })))));
    };
});
