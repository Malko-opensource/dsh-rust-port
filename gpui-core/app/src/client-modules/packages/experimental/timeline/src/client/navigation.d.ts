import type { IntervalReport, Task, Tree } from "../../../../../../client-types/packages/experimental/timeline/src/records.js";
export type DetailTarget = {
    kind: 'task';
    tree: Tree['id'];
    task: Task['id'];
} | {
    kind: 'report';
    report: IntervalReport['id'];
};
