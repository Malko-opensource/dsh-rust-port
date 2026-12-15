export class DeveloperToolsPreference {
    scope;
    enabled;
    constructor(scope) {
        this.scope = scope;
        this.enabled = {
            getSnapshot: () => scope.getSnapshot().value?.enabled ?? false,
            subscribe: (listener) => {
                let previous = this.enabled.getSnapshot();
                return scope.subscribe(() => {
                    const next = this.enabled.getSnapshot();
                    if (next === previous)
                        return;
                    previous = next;
                    listener();
                });
            },
        };
    }
    async setEnabled(enabled) {
        if (!await this.scope.set('enabled', enabled))
            throw new Error('Developer tools preference was not saved');
    }
}
