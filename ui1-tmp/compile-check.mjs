import {compile,compileModule} from '/Volumes/Backup/dsh-rust-port/node_modules/svelte/src/compiler/index.js';
import {readFileSync,readdirSync} from 'node:fs';
import {join} from 'node:path';
let errors=0,warnings=0;
for(const dir of process.argv.slice(2)) for(const f of readdirSync(dir)) {
  const p=join(dir,f); if(!/\.svelte(\.js)?$/.test(f)) continue; const src=readFileSync(p,'utf8');
  try {
    const r=f.endsWith('.svelte')?compile(src,{filename:p,generate:'client'}):f.endsWith('.svelte.js')?compileModule(src,{filename:p,generate:'client'}):null;
    if(r) for(const w of r.warnings){warnings++;console.log('WARN',p,w.code,w.message.split('\n')[0]);}
  } catch(e){errors++;console.log('ERROR',p,e.message.split('\n')[0]);}
}
console.log('errors',errors,'warnings',warnings);
