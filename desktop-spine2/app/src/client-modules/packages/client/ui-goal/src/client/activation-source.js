function sameSnapshot(left, right) {
    return left.id === right.id && left.revision === right.revision && left.activation === right.activation;
}
function activeRef(projection) {
    return projection?.goal.phase === 'active' ? projection.goal : undefined;
}
export function createGoalActivationSource(deps) {
    let snapshot = {};
    let subscriptions = 0;
    let disposers = [];
    let running = deps.session.getSnapshot().running;
    let eventEpoch = 0;
    let projectionEpoch = 0;
    let readEpoch = 0;
    const listeners = new Set();
    const publish = (next) => {
        if (sameSnapshot(snapshot, next))
            return;
        snapshot = next;
        for (const listener of listeners)
            listener();
    };
    const startRead = (ref) => {
        if (ref === undefined)
            return;
        const read = ++readEpoch;
        const startedAtEvent = eventEpoch;
        const startedAtProjection = projectionEpoch;
        void deps.getGoal().then((result) => {
            if (read !== readEpoch || startedAtEvent !== eventEpoch || startedAtProjection !== projectionEpoch)
                return;
            if (!result.ok)
                return;
            const goal = result.value;
            if (goal === undefined) {
                if (activeRef(deps.projection.getSnapshot()) === undefined)
                    publish({});
                return;
            }
            publish({ id: goal.id, revision: goal.revision, activation: goal.activation });
        }, (error) => {
            console.warn('[ui-goal] goal activation read failed:', error);
        });
    };
    const refreshProjection = () => {
        projectionEpoch++;
        const ref = activeRef(deps.projection.getSnapshot());
        if (ref === undefined) {
            if (snapshot.id !== undefined)
                publish({});
            return;
        }
        if (snapshot.id !== ref.id || snapshot.revision !== ref.revision) {
            publish({ id: ref.id, revision: ref.revision });
        }
        startRead(ref);
    };
    const onActivation = (goal) => {
        eventEpoch++;
        readEpoch++;
        publish(goal === undefined
            ? {}
            : { id: goal.id, revision: goal.revision, activation: goal.activation });
    };
    const onRunning = () => {
        const next = deps.session.getSnapshot().running;
        if (next === running)
            return;
        running = next;
        startRead(activeRef(deps.projection.getSnapshot()));
    };
    const onReset = () => {
        eventEpoch++;
        projectionEpoch++;
        startRead(activeRef(deps.projection.getSnapshot()));
    };
    const start = () => {
        disposers = [
            deps.projection.subscribe(refreshProjection),
            deps.session.subscribe(onRunning),
            deps.subscribeActivation(onActivation),
            deps.subscribeReset(onReset),
        ];
        running = deps.session.getSnapshot().running;
        refreshProjection();
    };
    const stop = () => {
        for (const dispose of disposers)
            dispose();
        disposers = [];
        readEpoch++;
    };
    return {
        getSnapshot: () => snapshot,
        subscribe(listener) {
            listeners.add(listener);
            if (subscriptions === 0)
                start();
            subscriptions++;
            return () => {
                listeners.delete(listener);
                subscriptions--;
                if (subscriptions === 0)
                    stop();
            };
        },
    };
}
