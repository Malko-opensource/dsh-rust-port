import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { ScheduleCatalogEntry, RRuleScheduleRecord } from "../../../../../../gateway/declarations/packages/schedule/schedule/src/client.js";
export declare function taskNextRunAt(task: Pick<ScheduleCatalogEntry, 'scheduledAt' | 'deliveryFloorEndsAt'>): string;
export declare function taskSessionId(task: Pick<ScheduleCatalogEntry, 'target' | 'lastDelivery'>): SessionId | undefined;
export declare function ruleFields(rrule: string): ReadonlyMap<string, string>;
export declare function hostFrequencyKind(task: RRuleScheduleRecord): 'once' | 'minutely' | 'hourly' | 'daily' | 'weekly' | 'monthly' | 'custom';
