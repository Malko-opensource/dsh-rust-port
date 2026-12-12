import {createServer} from '../../dsh-rust-port/node_modules/vite/dist/node/index.js';
import config from '../../dsh-rust-port/tools/ui-test/experimental/vitest.config.mjs';
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const D=FACTORY+'/dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/';
const server=await createServer({...config,configFile:false,root:FACTORY+'/dsh-rust-port',server:{middlewareMode:true},logLevel:'error'});
for(const n of ['Editor.module.css','SheetTabs.module.css']) {
  const r=await server.pluginContainer.resolveId(D+n,FACTORY+'/dsh-rust-port/tools/ui-test/experimental/x.js');
  console.log(n,'resolved',JSON.stringify(r));
  try { const t=await server.transformRequest(D+n); console.log(n,'transform', t?.code?.slice(0,80)); } catch(e) { console.log(n,'ERR',e.message.slice(0,300)); }
}
await server.close();
