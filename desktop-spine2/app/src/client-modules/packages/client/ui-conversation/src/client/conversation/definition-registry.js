import { Service } from "../../../../../../../ported/vendor/cordis/src/index.js";
import { notifySubscribers } from "../../../../../../../ported/packages/client/store/src/index.ts";
export class ConversationDefinitionRegistry {
    ctx;
    definitions = new Map();
    listeners = new Set();
    cached = [];
    constructor(ctx) {
        this.ctx = ctx;
        Object.defineProperty(this, Service.tracker, {
            value: { property: 'ctx' },
        });
    }
    entries() {
        return this.cached;
    }
    subscribe(listener) {
        this.listeners.add(listener);
        return () => { this.listeners.delete(listener); };
    }
    registerDefinition(key, definition, duplicateMessage, effectName) {
        if (this.definitions.has(key))
            throw new Error(duplicateMessage);
        const owner = this.ctx;
        const dispose = owner.effect(() => {
            this.definitions.set(key, definition);
            this.refresh();
            return () => {
                if (this.definitions.get(key) !== definition)
                    return;
                this.definitions.delete(key);
                this.refresh();
            };
        }, effectName);
        return () => { void dispose(); };
    }
    refresh() {
        this.cached = [...this.definitions.values()];
        notifySubscribers(this.listeners, '[ui-conversation] definition registry');
    }
}
