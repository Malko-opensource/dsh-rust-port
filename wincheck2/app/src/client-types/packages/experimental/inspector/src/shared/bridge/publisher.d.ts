import type { InspectorJsonValue } from "../../../../../../../client-modules/packages/experimental/inspector/src/shared/json.js";
import type { InspectorQuery, InspectorQueryRequester, InspectorQueryResultFor } from "./messages/query/commands.js";
export interface InspectorPublisher {
    publish(topic: string, payload: InspectorJsonValue, monotonicMs?: number): void;
}
export interface InspectorStatePublisher extends InspectorPublisher {
    setState(topic: string, payload: InspectorJsonValue, monotonicMs?: number): void;
}
export interface InspectorConnection extends InspectorStatePublisher, InspectorQueryRequester {
}
export declare abstract class InspectorSourceConnection implements InspectorConnection {
    protected abstract readonly publisher: InspectorStatePublisher;
    protected abstract readonly queries: InspectorQueryRequester;
    publish(topic: string, payload: InspectorJsonValue, monotonicMs?: number): void;
    setState(topic: string, payload: InspectorJsonValue, monotonicMs?: number): void;
    request<Query extends InspectorQuery>(query: Query): Promise<InspectorQueryResultFor<Query>>;
}
