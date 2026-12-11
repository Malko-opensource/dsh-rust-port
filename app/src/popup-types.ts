import type {Snippet} from "svelte";
export type PopupContent = Snippet | string | number | bigint | boolean | null | undefined | Iterable<PopupContent> | PromiseLike<PopupContent>;
type RefObject<T> = {current:T};
export interface MenuItem {
    id: string;
    label: PopupContent;
    disabled?: boolean;
    shortcut?: {
        keys: readonly string[];
        aria?: string | undefined;
    };
    icon?: PopupContent;
    danger?: boolean;
    submenu?: readonly MenuEntry[];
}
export interface MenuSeparator {
    type: 'separator';
    id: string;
}
export interface MenuLabel {
    type: 'label';
    id: string;
    text: string;
}
export type MenuEntry = MenuItem | MenuSeparator | MenuLabel;
export interface MenuItemButtonProps {
    children: PopupContent;
    shortcut?: MenuItem['shortcut'];
    icon?: PopupContent;
    current?: boolean;
    disabled?: boolean;
    disabledReason?: string | undefined;
    danger?: boolean;
    separatorBefore?: boolean;
    onSelect: () => void;
}
export type MenuProps = {
    open: boolean;
    contextual?: boolean;
    isExternalTrigger?: (node: Node) => boolean;
    returnFocus?: (() => HTMLElement | null) | undefined;
    exiting?: 'dismiss' | 'replace' | undefined;
    autoFocus?: boolean;
    anchor: PopupContent;
    items?: readonly MenuEntry[];
    submenuBackLabel?: string | undefined;
    children?: PopupContent;
    footer?: readonly MenuEntry[];
    search?: {
        label: string;
        clearLabel?: string | undefined;
        value: string;
        onChange: (value: string) => void;
        emptyMessage?: string | undefined;
        skipAutoFocusOnTouch?: boolean;
    } | undefined;
    maxVisibleRows?: number | undefined;
    selectedId?: string | undefined;
    selectedIds?: readonly string[] | undefined;
    onSelect?: (id: string) => void;
    onClose: () => void;
    align?: 'start' | 'end';
    side?: 'bottom' | 'top' | 'right';
    portal?: boolean;
    closeOnPointerLeave?: boolean;
    dense?: boolean;
    compact?: boolean;
    selection?: 'check' | 'fill';
    anchorRef?: RefObject<HTMLElement | null> | undefined;
    anchorPoint?: {
        readonly x: number;
        readonly y: number;
    } | undefined;
    minWidthFromAnchor?: boolean;
    className?: string | undefined;
    listClassName?: string | undefined;
};
export type ToastProps = {
    text: string;
    icon?: PopupContent;
    tone?: 'success';
    anchor?: HTMLElement | null;
    holdMs?: number;
    actions?: readonly {
        label: string;
        prefix?: string;
        onClick: () => void;
    }[];
    onDone: () => void;
};
export interface PointerGrace {
    arm: () => void;
    cancel: () => void;
}
export type ConnectionIndicatorState = 'disconnected' | 'connecting' | 'recovered';
export type ConnectionIndicatorProps = {
    state: ConnectionIndicatorState | undefined;
    disconnectedLabel: string;
    connectingLabel: string;
    recoveredLabel: string;
    reconnectActionLabel: string;
    restartActionLabel: string;
    onReconnect: () => void;
};
export type StateDotState = 'done' | 'warning' | 'ongoing' | 'error' | 'idle';
export type StateDotProps = {
    state: StateDotState;
    size?: number | undefined;
    className?: string | undefined;
    appearance?: 'dot' | 'step';
};
