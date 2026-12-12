// Compile the given .svelte files (client mode) and print warnings/errors.
import {compile} from '/Volumes/Backup/dsh-rust-port/node_modules/svelte/src/compiler/index.js';
import {readFileSync} from 'node:fs';
let bad=0;
for(const p of process.argv.slice(2)){try{const r=compile(readFileSync(p,'utf8'),{filename:p,generate:'client'});
  for(const w of r.warnings){bad++;console.log('WARN',p,w.code,w.message.split('\n')[0]);}}catch(e){bad++;console.log('ERROR',p,e.message.split('\n')[0]);}}
console.log(process.argv.length-2,'files',bad,'problems');
