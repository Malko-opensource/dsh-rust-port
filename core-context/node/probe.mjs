import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const A=FACTORY+'/dsh-rust-port-checks/original-841f76d/packages/context/agent-instructions/src/';
const R = await import(A+'render.ts');
console.log(Object.keys(R));
