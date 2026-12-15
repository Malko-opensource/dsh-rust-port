declare const UNDEFINED_VOID_ONLY: unique symbol;
type VoidOrUndefinedOnly = void | {
    [UNDEFINED_VOID_ONLY]: never;
};
interface DO_NOT_USE_OR_YOU_WILL_BE_FIRED_CALLBACK_REF_RETURN_VALUES {
}
interface DO_NOT_USE_OR_YOU_WILL_BE_FIRED_EXPERIMENTAL_KEY_TYPES {
}
export interface RefObject<T> {
    current: T;
}
export interface MutableRefObject<T> {
    current: T;
}
export type RefCallback<T> = {
    bivarianceHack(instance: T | null): void | (() => VoidOrUndefinedOnly) | DO_NOT_USE_OR_YOU_WILL_BE_FIRED_CALLBACK_REF_RETURN_VALUES[keyof DO_NOT_USE_OR_YOU_WILL_BE_FIRED_CALLBACK_REF_RETURN_VALUES];
}["bivarianceHack"];
export type Key = string | number | bigint | DO_NOT_USE_OR_YOU_WILL_BE_FIRED_EXPERIMENTAL_KEY_TYPES[keyof DO_NOT_USE_OR_YOU_WILL_BE_FIRED_EXPERIMENTAL_KEY_TYPES];
export type SetStateAction<S> = S | ((prevState: S) => S);
export type Dispatch<A> = (value: A) => void;
export type DispatchWithoutAction = () => void;
export interface HTMLAttributes<T extends EventTarget> {
    onContextMenu?: NonNullable<import("svelte/elements").HTMLAttributes<T>["oncontextmenu"]> | undefined;
    onKeyDown?: NonNullable<import("svelte/elements").HTMLAttributes<T>["onkeydown"]> | undefined;
    onKeyUp?: NonNullable<import("svelte/elements").HTMLAttributes<T>["onkeyup"]> | undefined;
    onMouseDown?: NonNullable<import("svelte/elements").HTMLAttributes<T>["onmousedown"]> | undefined;
    onMouseUp?: NonNullable<import("svelte/elements").HTMLAttributes<T>["onmouseup"]> | undefined;
    onPointerDown?: NonNullable<import("svelte/elements").HTMLAttributes<T>["onpointerdown"]> | undefined;
    onPointerUp?: NonNullable<import("svelte/elements").HTMLAttributes<T>["onpointerup"]> | undefined;
    onClick?: NonNullable<import("svelte/elements").HTMLAttributes<T>["onclick"]> | undefined;
    onFocus?: NonNullable<import("svelte/elements").HTMLAttributes<T>["onfocus"]> | undefined;
    onBlur?: NonNullable<import("svelte/elements").HTMLAttributes<T>["onblur"]> | undefined;
    tabIndex?: NonNullable<import("svelte/elements").HTMLAttributes<T>["tabindex"]> | undefined;
}
export type ComponentType<P = {}> = (internals: Parameters<import("svelte").Component>[0], props: P) => ReturnType<import("svelte").Component>;
export type FC<P = {}> = ComponentType<P>;
export type FunctionComponent<P = {}> = ComponentType<P>;
export type ReactNode = import("svelte").Snippet | string | number | bigint | boolean | null | undefined | Iterable<ReactNode> | PromiseLike<ReactNode>;
