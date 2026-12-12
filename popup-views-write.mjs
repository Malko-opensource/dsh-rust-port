// Write tools/popup-views.mjs output to the generated files (only those files).
import {readFileSync,writeFileSync} from 'node:fs';
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const root=FACTORY+'/dsh-rust-port/';
const {popupViews,popupSources}=await import(root+'tools/popup-views.mjs');
const files=new Map(popupSources.map(p=>[p,readFileSync(root+'upstream/adapters/'+p,'utf8')]));
for(const [target,source] of popupViews(files)) { if(source!==readFileSync(root+target,'utf8')){writeFileSync(root+target,source);console.log('wrote',target);} }
