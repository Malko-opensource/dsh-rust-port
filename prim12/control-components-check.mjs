// Run tools/control-components.mjs for every manifest row (as port.test.mjs does) and compare with the files on disk.
import {readFileSync} from 'node:fs';
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const root=FACTORY+'/dsh-rust-port/';
const {controlComponent,controlIndex,controlPublicExports}=await import(root+'tools/control-components.mjs');
const read=p=>readFileSync(root+p,'utf8');
const manifest=JSON.parse(read('upstream/translated.json'));
const icons=new Set(manifest.iconModules.flatMap(m=>m.components.map(i=>i.name)));
const styles=new Set(manifest.styles.map(e=>e.path));
const {owners}=controlPublicExports(read('upstream/adapters/'+controlIndex));
for(const row of manifest.controlComponents){
  const g=controlComponent(row.path,read(row.source),styles,icons,owners);
  console.log(g.code===read(row.target)?'same':'DIFF',row.target,JSON.stringify(g.dependencies)===JSON.stringify(row.dependencies)?'':'DEPS');
}
if(process.argv[2]==='--stage'){const {writeFileSync,mkdirSync}=await import('node:fs');for(const row of manifest.controlComponents){const g=controlComponent(row.path,read(row.source),styles,icons,owners);if(g.code!==read(row.target)){const f=FACTORY+'/dsh-rust-port-checks/prim12/control-staged/'+row.target;mkdirSync(f.slice(0,f.lastIndexOf('/')),{recursive:true});writeFileSync(f,g.code);}}}
