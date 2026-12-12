// Compile every Svelte file of the terminal UI port; prints errors and warnings.
import {readdirSync,readFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const require=createRequire(new URL('../../dsh-rust-port/package.json',import.meta.url));
const {compile}=await import('../../dsh-rust-port/node_modules/svelte/src/compiler/index.js');
const dir=FACTORY+'/dsh-rust-port/app/src/sidebar-terminal/';
let errors=0;
for(const name of readdirSync(dir).filter(n=>n.endsWith('.svelte'))) {
  try {
    const r=compile(readFileSync(dir+name,'utf8'),{filename:name,generate:'client'});
    for(const w of r.warnings) console.log('WARN',name,w.code,w.message.split('\n')[0]);
  } catch(e) { errors++; console.log('ERROR',name,e.message.split('\n')[0]); }
}
console.log('files compiled, errors:',errors);
