export function derive(source, project) {
    let seen;
    let value;
    return {
        getSnapshot: () => {
            const snapshot = source.getSnapshot();
            if (value === undefined || snapshot !== seen) {
                seen = snapshot;
                value = project(snapshot);
            }
            return value;
        },
        subscribe: listener => source.subscribe(listener),
    };
}
