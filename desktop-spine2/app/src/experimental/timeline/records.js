// Client copy of the parts of packages/experimental/timeline/src/records.ts the views use: taskReceiptSchema (a
// conversation card shows a saved receipt only when its metadata still matches the recorded shape), statuses, newId.
// Original records.ts: `import { randomUUID } from '@deepseek-ai/dsh-util-crypto'`; the carried copy of that helper.
import { randomUUID } from '../../ported/packages/util/crypto/src/browser-base64.js';
import { z } from 'zod';

const id = z.string().trim().min(1).max(80);
const timestampSchema = z.number().nonnegative().max(8640000000000000);
const statuses = ['pending', 'active', 'paused', 'blocked', 'done', 'retired'];

export const taskReceiptSchema = z.object({
  version: z.literal(1),
  tree: id,
  title: z.string().min(1).max(120),
  branch: z.string().max(120).nullable(),
  at: timestampSchema,
  previousAt: timestampSchema.nullable(),
  before: z.number().min(0).max(1),
  after: z.number().min(0).max(1),
  total: z.number().int().positive().max(1000),
  tasks: z.array(z.object({
    id,
    title: z.string().min(1).max(120),
    note: z.string().max(400),
    status: z.enum(statuses),
    before: z.number().min(0).max(1),
    after: z.number().min(0).max(1),
  }).strict()).min(1).max(6),
}).strict().refine(receipt => receipt.total >= receipt.tasks.length);

export const metadataSchema = z.object({ timeline: taskReceiptSchema.nullable() });

/** Status values accepted in saved task data. */
export { statuses };

/** A short random identifier for a new tree, report or note. */
export function newId(kind, hex = randomUUID().replaceAll('-', '')) {
  return `${kind}-${hex.slice(0, 16)}`;
}
