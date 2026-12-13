export function menuEntries(actions, catalog, renderSlot) {
    return actions.flatMap((action) => {
        const shortcut = catalog.find(entry => entry.id === action.commandId);
        const item = { id: action.id, label: action.label,
            ...(shortcut === undefined ? {} : { shortcut }),
            ...(action.disabled === undefined ? {} : { disabled: action.disabled }),
            ...(action.danger === undefined ? {} : { danger: action.danger }),
            ...(action.icon === undefined ? {} : {
                icon: renderSlot('contextMenu.icon', { icon: action.icon }, { entryKey: action.icon.key }),
            }),
            ...(action.children === undefined ? {} : { submenu: menuEntries(action.children, catalog, renderSlot) }),
        };
        return action.separatorBefore ? [{ type: 'separator', id: `${action.id}:separator` }, item] : [item];
    });
}
