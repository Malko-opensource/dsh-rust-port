// Runs the experimental UI tests with the session-host worker's edited host-stream files served in place of the
// product's (load hook only; the product files are untouched).
import {readFileSync} from 'node:fs';
import experimental from '../../../dsh-rust-port/tools/ui-test/experimental/vitest.config.mjs';
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const EDITED=FACTORY+'/dsh-rust-port-checks/core-session-host/patches/edited/app/src/';
const PRODUCT=FACTORY+'/dsh-rust-port/app/src/';
const swapped=new Set(['host-stream-iterator.js','host-stream.js']);
export default {
  ...experimental,
  root:FACTORY+'/dsh-rust-port',
  plugins:[{name:'session-host-patches',enforce:'pre',load(id){
    const path=id.split('?')[0];
    if(!path.startsWith(PRODUCT))return null;
    const name=path.slice(PRODUCT.length);
    return swapped.has(name)?readFileSync(EDITED+name,'utf8'):null;
  }},...experimental.plugins],
};
