import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
export default { root: FACTORY+'/dsh-rust-port-checks/ui1-tmp/build-check', logLevel: 'warn', resolve: { alias: { 'rrule': FACTORY+'/dsh-rust-port-checks/original-841f76d/packages/util/time/node_modules/rrule', '@js-temporal/polyfill': FACTORY+'/dsh-rust-port-checks/original-841f76d/packages/util/time/node_modules/@js-temporal/polyfill' } },
  build: { outDir: FACTORY+'/dsh-rust-port-checks/ui1-tmp/build-check/out', emptyOutDir: true, minify: false, lib: { entry: FACTORY+'/dsh-rust-port-checks/ui1-tmp/build-check/entry.js', formats: ['es'], fileName: 'entry' } } };
