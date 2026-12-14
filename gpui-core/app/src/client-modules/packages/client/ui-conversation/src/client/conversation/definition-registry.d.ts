import { type Context } from "../../../../../../../gateway/declarations/vendor/cordis/src/index.js";
export declare abstract class ConversationDefinitionRegistry<Definition> {
    protected readonly ctx: Context;
    protected readonly definitions: Map<string, Definition>;
    private listeners;
    private cached;
    constructor(ctx: Context);
    entries(): readonly Definition[];
    subscribe(listener: () => void): () => void;
    protected registerDefinition(key: string, definition: Definition, duplicateMessage: string, effectName: string): () => void;
    protected refresh(): void;
}
