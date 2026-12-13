/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type {} from "../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
import type {} from "../../../../../../client-types/packages/client/ui-chat/src/client/index.js";
import type {} from "../../../../../../client-types/packages/client/ui-context-menu/src/client/index.js";
import type {} from "../../../../../../client-types/packages/client/ui-session/src/client/index.js";
import type { ObservableSnapshot } from "../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { InjectFace, PropsLocale, PropsRenderFactories, PropsRenderSlots, PropsRuntime } from "../../../ui-slots/src/client/index.js";
import type { RemoteHostFacts } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { StateDotState } from "../../../../../../client-type-fragments/packages/client/ui-primitives/src/client/StateDot.js";
import type { NS } from "../../../../../../ported/packages/client/ui-session-panel/src/client/locales.ts";
declare module "../../../ui-slots/src/client/index.js" {
    interface SlotMap {
        'conversation.session.panel.section': {
            kind: 'list';
            scope: 'session';
            owner: SessionPanelSectionOwnerProps;
        };
        'conversation.session.panel.section.actions': {
            kind: 'keyed';
            scope: 'session';
        };
        'conversation.session.panel.indicator': {
            kind: 'list';
            scope: 'session';
            inline: true;
            owner: SessionPanelIndicatorOwnerProps;
        };
        'conversation.session.panel.environment.row': {
            kind: 'list';
            scope: 'session';
            owner: SessionPanelSectionOwnerProps;
        };
    }
    interface SlotFactoryMap {
        'conversation.session.panel.fold': {
            scope: 'root';
            props: PanelFoldProps;
        };
        'conversation.session.panel.details': {
            scope: 'root';
            props: PanelDetailsProps;
        };
    }
}
export interface PanelDetailsProps {
    readonly title?: string | undefined;
    readonly lines?: readonly string[] | undefined;
    readonly status?: {
        readonly state: StateDotState;
        readonly label: string;
    } | undefined;
    readonly facts?: readonly PanelDetailsFact[] | undefined;
}
export interface PanelDetailsFact {
    readonly kind: 'tokens' | 'duration';
    readonly label: string;
}
export interface PanelFoldProps {
    readonly expanded: boolean;
    readonly label: string;
    readonly name: string;
    readonly onToggle: () => void;
}
export type SessionPanelPresentation = 'docked' | 'overlay';
export interface SessionPanelSectionOwnerProps {
    readonly presentation: SessionPanelPresentation;
    readonly dismissOverlay: () => void;
}
export interface SessionPanelIndicatorOwnerProps {
    readonly panelShown: boolean;
}
export interface SessionPanelSectionEntry {
    readonly id: string;
    readonly label: string;
}
export interface SessionPanelVisibility {
    readonly pinned: boolean;
    readonly overlay: SessionId | null;
}
export type SessionPanelDockable = ReadonlyMap<SessionId, boolean>;
export type SessionPanelProbes = ReadonlyMap<string, boolean>;
export interface SessionPanelToggleInjected {
    readonly hooks: {
        readonly visibility: ObservableSnapshot<SessionPanelVisibility>;
        readonly dockable: ObservableSnapshot<SessionPanelDockable>;
    };
    readonly toggle: (sessionId: SessionId) => void;
}
export interface SessionPanelInjected {
    readonly hooks: {
        readonly visibility: ObservableSnapshot<SessionPanelVisibility>;
        readonly sections: ObservableSnapshot<readonly SessionPanelSectionEntry[]>;
        readonly probes: ObservableSnapshot<SessionPanelProbes>;
    };
    readonly createProbeRef: (sessionId: SessionId, probe: string) => (element: HTMLElement | null) => void;
    readonly closeOverlay: (sessionId: SessionId) => void;
    readonly moveSection: (id: string, target: string, placement: 'before' | 'after') => void;
}
export interface ProjectRowInjected {
    readonly hooks: {
        readonly host: ObservableSnapshot<RemoteHostFacts>;
    };
}
export type SessionPanelToggleProps = PropsRuntime<'conversation.session.header.utilities'> & PropsRenderSlots<'conversation.session.panel.indicator'> & InjectFace<SessionPanelToggleInjected> & PropsLocale<typeof NS>;
export type SessionPanelProps = PropsRuntime<'conversation.chat.aside'> & PropsRenderSlots<'conversation.session.panel.section' | 'conversation.session.panel.section.actions'> & InjectFace<SessionPanelInjected> & PropsLocale<typeof NS>;
export type EnvironmentSectionProps = PropsRuntime<'conversation.session.panel.section'> & PropsRenderSlots<'conversation.session.panel.environment.row'>;
export type ProjectRowProps = PropsRuntime<'conversation.session.panel.environment.row'> & PropsRenderFactories & InjectFace<ProjectRowInjected> & PropsLocale<typeof NS>;
