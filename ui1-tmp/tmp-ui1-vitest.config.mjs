// Parity tests of the experimental client UI ports. Extends the shared UI test config with this folder's tests and
// resolves the original's workspace package names (tsconfig.base.json paths) for files inside the original checkout.
import {existsSync,readFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {join,resolve,sep} from 'node:path';
import base from '../vitest.config.mjs';
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks

export const ORIGINAL=resolve(process.env.DSH_ORIGINAL_ROOT ?? FACTORY+'/dsh-rust-port-checks/original-841f76d');
const tsconfig=JSON.parse(readFileSync(ORIGINAL+'/tsconfig.base.json','utf8').replace(/^\s*\/\/.*$/gm,''));
const paths=tsconfig.compilerOptions.paths;
const exact=new Map(),wildcard=[];
for(const [key,[target]] of Object.entries(paths)) {
  if(key.endsWith('/*')) wildcard.push([key.slice(0,-1),resolve(ORIGINAL,target.slice(0,-1))]);
  else exact.set(key,resolve(ORIGINAL,target));
}
// Vite module ids use forward slashes on every platform: compare against the checkout root in that form (on Windows
// `resolve()` yields backslashes, which no module id starts with).
const slashes=path=>path.split(sep).join('/');
const originalRoot=slashes(ORIGINAL)+'/';
// Dependencies of the util-time port (app/src/experimental/shared/util-time) that the product's package.json does not
// list yet: tests resolve them as the original util-time source does, to the same module instances, the versions packages/util/time/package.json pins.
const UTIL_TIME_IMPORTER=ORIGINAL+'/packages/util/time/src/index.ts';
const utilTimeDependencies=new Set(['@js-temporal/polyfill','rrule']);
// The original's source-mode test configs transform standard TypeScript decorators before Vite parses a file
// (vitest.shared.ts standardDecoratorPlugin); its decorated packages (for example dsh-llm, which the ui-schedule specs
// reach) need the same transform here, with the original's own TypeScript.
const decoratorSyntax=/^\s*@[A-Za-z_$][\w$]*/m;
let typescript;
const standardDecorators={
  name:'original-standard-decorators',
  enforce:'pre',
  transform(code,id) {
    const file=id.split('?',1)[0];
    if(!slashes(file).startsWith(originalRoot) || !/\.[cm]?tsx?$/.test(file) || !decoratorSyntax.test(code)) return;
    typescript??=createRequire(ORIGINAL+'/package.json')('typescript');
    const result=typescript.transpileModule(code,{fileName:file,compilerOptions:{
      target:typescript.ScriptTarget.ES2024,module:typescript.ModuleKind.ESNext,
      jsx:file.endsWith('x')?typescript.JsxEmit.ReactJSX:undefined,sourceMap:true,
    }});
    return {code:result.outputText.replace(/\n?\/\/# sourceMappingURL=.*$/u,'\n'),map:result.sourceMapText};
  },
};

// The original's client test runtime imports each roster row's `/client` entry with a computed specifier
// (packages/test-support/client-runtime/src/assembly/modules.ts importClient). The module runner fetches a computed bare
// specifier as a Node package without this config's resolver, and refuses an out-of-root file by absolute or /@fs/ URL
// that import analysis has not seen; so that import first tries a literal import of each `/client` entry the original's
// tsconfig paths name, which import analysis resolves (through the resolver above, and through vi.mock) like any other.
const clientEntries=[...exact.keys()].filter(key=>key.endsWith('/client'))
  .concat([...exact].filter(([key,target])=>!exact.has(key+'/client') && existsSync(join(target,'client/index.ts'))).map(([key])=>key+'/client'));
const RUNTIME_IMPORT='import(/* @vite-ignore */ `${name}/client`)';
const clientRuntimeImports={
  name:'original-client-runtime-imports',
  enforce:'pre',
  transform(code,id) {
    if(!slashes(id.split('?',1)[0]).endsWith('/packages/test-support/client-runtime/src/assembly/modules.ts')) return;
    if(!code.includes(RUNTIME_IMPORT)) throw new Error('original-client-runtime-imports: the computed /client import changed in '+id);
    const loaders=clientEntries.map(key=>JSON.stringify(key)+':()=>import('+JSON.stringify(key)+')').join(',');
    return code.replace(RUNTIME_IMPORT,'(({'+loaders+'})[`${name}/client`]?.() ?? '+RUNTIME_IMPORT+')');
  },
};

export default {
  ...base,
  // Own optimizer cache so parallel UI test runs of other agents do not race on node_modules/.vite.
  cacheDir:'node_modules/.vite-experimental-ui',
  plugins:[{
    name:'original-workspace-paths',
    enforce:'pre',
    async resolveId(source,importer) {
      if(importer && utilTimeDependencies.has(source) && !slashes(importer).startsWith(originalRoot))
        return (await this.resolve(source,UTIL_TIME_IMPORTER,{skipSelf:true}))?.id ?? null;
      if(!importer || !slashes(importer).startsWith(originalRoot)) return null;
      let target=exact.get(source);
      // `resolve` drops the mapping's trailing separator, so the suffix is joined as a path segment (src/* + foo -> src/foo).
      if(!target) for(const [prefix,dir] of wildcard) if(source.startsWith(prefix)) { target=join(dir,source.slice(prefix.length)); break; }
      // A package mapped to its src/ directory whose `/client` entry tsconfig does not list (dsh-client-locale): the
      // checkout's lib/ holds the runnable install's loader bundles, so the entry resolves to src/client/index.ts.
      if(!target && source.endsWith('/client')) {
        const root=exact.get(source.slice(0,-'/client'.length));
        if(root && existsSync(join(root,'client/index.ts'))) target=join(root,'client/index.ts');
      }
      if(!target) return null;
      return (await this.resolve(target,importer,{skipSelf:true}))?.id ?? target;
    },
  },clientRuntimeImports,standardDecorators,...base.plugins],
  // Tests name original modules as `@dsh-original/packages/...`, resolved against the configured checkout.
  resolve:{...base.resolve,alias:[...[base.resolve?.alias ?? []].flat(),{find:/^@dsh-original\//,replacement:slashes(ORIGINAL)+'/'}]},
  test:{...base.test,include:['tools/ui-test/experimental/*.test.js'],testTimeout:180000,hookTimeout:180000,
    // The original's client test runtime imports each roster package's `/client` entry with a computed specifier
    // (packages/test-support/client-runtime/src/assembly/modules.ts); run as an external module, Node would resolve it
    // without the original's tsconfig paths, so that runtime is inlined, as the original's own runs execute it.
    server:{...base.test?.server,deps:{...base.test?.server?.deps,inline:[...(base.test?.server?.deps?.inline ?? []),/\/packages\/test-support\/client-runtime\//]}}},
};
