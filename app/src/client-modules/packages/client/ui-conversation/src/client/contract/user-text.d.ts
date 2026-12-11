import type { UserTextDataMap, UserTextFacts } from "../../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
export type UserTextId = Extract<keyof UserTextDataMap, string>;
type JsonPayload<T> = T extends string | number | boolean | null ? T : T extends (...args: never[]) => unknown ? never : T extends readonly unknown[] ? {
    readonly [K in keyof T]: JsonPayload<T[K]>;
} : T extends object ? {
    readonly [K in keyof T]: JsonPayload<T[K]>;
} : never;
export interface UserTextDocumentInput {
    readonly text: string;
    readonly facts: Readonly<Partial<UserTextFacts>>;
}
export type UserTextNode<K extends UserTextId = UserTextId> = {
    [Id in K]: {
        readonly id: Id;
        readonly start: number;
        readonly end: number;
        readonly data: JsonPayload<UserTextDataMap[Id]>;
    };
}[K];
export interface UserTextTransformContext {
    read<K extends keyof UserTextFacts>(key: K): UserTextFacts[K] | undefined;
}
export interface UserTextRule<out Id extends string = string> {
    readonly id: Id;
    readonly order: number;
    match(this: void, text: string, from: number, context: UserTextTransformContext): (UserTextNode & {
        readonly id: Id;
    }) | UserTextNode<'text'> | undefined;
}
export type UserTextEvaluator = (input: UserTextDocumentInput) => readonly UserTextNode[];
export {};
