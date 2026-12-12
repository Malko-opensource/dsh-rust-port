import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const O=FACTORY+'/dsh-rust-port-checks/original-841f76d/';
const { default: z } = await import(O+'vendor/schemastery/lib/index.mjs');
const S = z.object({
    maxReferences: z.number().step(1).min(1).max(3).default(3),
    candidateLimit: z.number().step(1).min(1).default(50),
    maxReferenceBytes: z.number().step(1).min(1),
    referenceContextFraction: z.number().min(0).max(1).default(0.2),
  })
for (const c of [{}, undefined, {maxReferences:0},{maxReferences:4},{maxReferences:1.5},{candidateLimit:0},{maxReferenceBytes:0},{maxReferenceBytes:2.5},{referenceContextFraction:-0.1},{referenceContextFraction:1.5},{maxReferences:'x'},{maxReferenceBytes:100}]) {
  try { console.log(JSON.stringify(c), '=>', JSON.stringify(S(c))) } catch (e) { console.log(JSON.stringify(c), 'ERR', e.message) }
}
