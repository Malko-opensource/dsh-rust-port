import type { ProcessActivitySummary } from "../contract/process-groups.js";
import type { ChatNode } from "../contract/chat-nodes.js";
export declare function processActivity(nodes: readonly ChatNode[]): ProcessActivitySummary;
