// Runs the experimental UI tests with the session-host worker's edited host-stream files served in place of the
// product's (load hook only; the product files are untouched).
import {readFileSync} from 'node:fs';
import experimental from '/Volumes/Backup/dsh-rust-port/tools/ui-test/experimental/vitest.config.mjs';
const EDITED='/Volumes/Backup/dsh-rust-port-checks/core-session-host/patches/edited/app/src/';
const PRODUCT='/Volumes/Backup/dsh-rust-port/app/src/';
const swapped=new Set(['host-stream-iterator.js','host-stream.js']);
export default {
  ...experimental,
  root:'/Volumes/Backup/dsh-rust-port',
  plugins:[{name:'session-host-patches',enforce:'pre',load(id){
    const path=id.split('?')[0];
    if(!path.startsWith(PRODUCT))return null;
    const name=path.slice(PRODUCT.length);
    return swapped.has(name)?readFileSync(EDITED+name,'utf8'):null;
  }},...experimental.plugins],
};
