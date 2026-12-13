import type { HostObservable } from "../../../../ui-slots/src/client/index.js";
export declare function derive<S, T>(source: HostObservable<S>, project: (snapshot: S) => T): HostObservable<T>;
