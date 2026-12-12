// Compile every .svelte under the given dirs (client mode) and print warnings/errors.
// Usage: node /Volumes/Backup/dsh-rust-port-checks/svelte-check.mjs <dir>...
import {compile} from '/Volumes/Backup/dsh-rust-port/node_modules/svelte/src/compiler/index.js';
import {readFileSync,readdirSync,statSync} from 'node:fs';
import {join} from 'node:path';
let files=0,bad=0;
const walk=d=>{for(const f of readdirSync(d)){const p=join(d,f);if(statSync(p).isDirectory())walk(p);else if(p.endsWith('.svelte')){files++;
  try{const r=compile(readFileSync(p,'utf8'),{filename:p,generate:'client'});for(const w of r.warnings){bad++;console.log('WARN',p,w.code,w.message.split('\n')[0]);}}
  catch(e){bad++;console.log('ERROR',p,e.message.split('\n')[0]);}}}};
for(const d of process.argv.slice(2))walk(d);
console.log(files,'files',bad,'problems');
