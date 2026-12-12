import {createServer} from '/Volumes/Backup/dsh-rust-port/node_modules/vite/dist/node/index.js';
import config from '/Volumes/Backup/dsh-rust-port/tools/ui-test/experimental/vitest.config.mjs';
const D='/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/';
const server=await createServer({...config,configFile:false,root:'/Volumes/Backup/dsh-rust-port',server:{middlewareMode:true},logLevel:'error'});
for(const n of ['Editor.module.css','SheetTabs.module.css']) {
  const r=await server.pluginContainer.resolveId(D+n,'/Volumes/Backup/dsh-rust-port/tools/ui-test/experimental/x.js');
  console.log(n,'resolved',JSON.stringify(r));
  try { const t=await server.transformRequest(D+n); console.log(n,'transform', t?.code?.slice(0,80)); } catch(e) { console.log(n,'ERR',e.message.slice(0,300)); }
}
await server.close();
