/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type { ConversationBinding } from "../../../../../../../../client-types/packages/client/ui-conversation/src/client/conversation/assembly.js";
import type { InspectorObjectReference } from "../objects.js";
type Reference = Omit<InspectorObjectReference, 'rowKey'>;
export declare class ChatObjectIndex {
    private readonly binding;
    private readonly identities;
    private readonly indexed;
    constructor(binding: ConversationBinding);
    reference(value: object): Reference | undefined;
    private chat;
    private register;
    private location;
    private refresh;
}
export {};
