import { Context } from "../../../../../../../ported/vendor/cordis/src/index.js";
import { CordisTreeCollector } from "./collector.js";
export function observeCordisTree(ctx, listener, limits) {
    const collector = new CordisTreeCollector(ctx[Context.root], limits);
    let scheduled = false;
    let closed = false;
    const publish = () => {
        scheduled = false;
        if (closed)
            return;
        listener(collector.snapshot());
    };
    const schedule = () => {
        if (scheduled || closed)
            return;
        scheduled = true;
        queueMicrotask(publish);
    };
    const disposers = [
        ctx.on('internal/plugin', schedule, { global: true }),
        ctx.on('internal/status', schedule, { global: true }),
    ];
    publish();
    return () => {
        if (closed)
            return;
        closed = true;
        for (const dispose of disposers)
            dispose();
        collector.close();
    };
}
