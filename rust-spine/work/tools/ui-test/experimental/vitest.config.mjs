// Parity tests of the experimental client UI ports. Extends the shared UI test config with this folder's tests and
// resolves the original's workspace package names (tsconfig.base.json paths) for files inside the original checkout.
import {ORIGINAL_ROOT} from '../../sibling-repos.mjs';
import {readFileSync} from 'node:fs';
import {join,resolve,sep} from 'node:path';
import base from '../vitest.config.mjs';

export const ORIGINAL=ORIGINAL_ROOT;
const tsconfig=JSON.parse(readFileSync(ORIGINAL+'/tsconfig.base.json','utf8').replace(/^\s*\/\/.*$/gm,''));
const paths=tsconfig.compilerOptions.paths;
const exact=new Map(),wildcard=[];
for(const [key,[target]] of Object.entries(paths)) {
  if(key.endsWith('/*')) wildcard.push([key.slice(0,-1),resolve(ORIGINAL,target.slice(0,-1))]);
  else exact.set(key,resolve(ORIGINAL,target));
}
const originalRoot=ORIGINAL+sep;

export default {
  ...base,
  // Own optimizer cache so parallel UI test runs of other agents do not race on node_modules/.vite.
  cacheDir:'node_modules/.vite-experimental-ui',
  plugins:[{
    name:'original-workspace-paths',
    enforce:'pre',
    async resolveId(source,importer) {
      if(!importer || !importer.startsWith(originalRoot)) return null;
      let target=exact.get(source);
      // `resolve` drops the mapping's trailing separator, so the suffix is joined as a path segment (src/* + foo -> src/foo).
      if(!target) for(const [prefix,dir] of wildcard) if(source.startsWith(prefix)) { target=join(dir,source.slice(prefix.length)); break; }
      if(!target) return null;
      return (await this.resolve(target,importer,{skipSelf:true}))?.id ?? target;
    },
  },...base.plugins],
  test:{...base.test,include:['tools/ui-test/experimental/*.test.js'],testTimeout:180000,hookTimeout:180000},
};
