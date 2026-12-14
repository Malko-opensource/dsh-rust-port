import type { SessionProjectionSummaryExcluded } from "../../../../../gateway/declarations/packages/session/session-projection/src/types.js";
export interface TodoItem {
    content: string;
    status: 'pending' | 'in_progress' | 'completed';
}
declare module "../../../../../gateway/declarations/packages/core/session/src/types.js" {
    interface SessionEventMap {
        'todo/write': {
            todos: TodoItem[];
        };
    }
}
declare module "../../../../../gateway/declarations/packages/session/session-projection/src/types.js" {
    interface SessionProjectionMap {
        todos: SessionProjectionSummaryExcluded<TodoItem[]> | null;
    }
}
