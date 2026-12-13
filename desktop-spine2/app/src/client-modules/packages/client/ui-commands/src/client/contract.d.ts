/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type { ComponentType } from "../../../../../../presentation-types.js";
import type { Context as ClientContext } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { ClientSessionContext } from "../../../../../../client-types/packages/client/ui-input-trigger/src/client/index.js";
import type { IconProps } from "../../../../../../ported/packages/client/ui-primitives/src/client/icons/props.ts";
export interface SelectConfirmation {
    readonly title: string;
    readonly description: string;
    readonly acknowledgeLabel: string;
    readonly cancelLabel: string;
    readonly confirmLabel: string;
}
export interface SelectOptionGroup {
    readonly name: string;
    readonly label: string;
}
export interface SelectOption {
    readonly id: string;
    readonly label: string;
    readonly badge?: string;
    readonly detail?: string;
    readonly group?: SelectOptionGroup;
    readonly active?: boolean;
    readonly confirmation?: SelectConfirmation;
}
export interface PopupSearchLabels {
    readonly placeholder: string;
    readonly empty: string;
    readonly noResults: string;
}
export interface PopupSelectSpec {
    readonly kind: 'popupSelect';
    searchLabels?(): PopupSearchLabels;
    options(session: ClientSessionContext, signal: AbortSignal): Promise<readonly SelectOption[]>;
    onSelect(option: SelectOption, session: ClientSessionContext): void | Promise<void>;
}
export interface ActionSpec {
    readonly kind: 'action';
    run(session: ClientSessionContext): void;
}
export type CommandUiSpec = PopupSelectSpec | ActionSpec;
export interface CommandContribution {
    readonly name: string;
    label?(): string;
    description?(): string;
    readonly icon?: ComponentType<IconProps>;
    available(session: ClientSessionContext): boolean;
    readonly ui: CommandUiSpec;
}
export interface CommandDecoration {
    readonly name: string;
    available(session: ClientSessionContext): boolean;
    readonly ui: CommandUiSpec;
}
export interface CommandUiContract {
    register(contribution: CommandContribution): () => void;
    decorate(decoration: CommandDecoration): () => void;
    dismiss(name: string): void;
    popupFor(actx: ClientContext): unknown;
}
