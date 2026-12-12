// Compile every .svelte / .svelte.js file in the port's app/src/primitives and the primitives parity probes.
// Run: node /Volumes/Backup/dsh-rust-port-checks/svelte-compile-primitives.mjs
import {createRequire} from 'node:module';
import {readdirSync,readFileSync} from 'node:fs';
const PORT='/Volumes/Backup/dsh-rust-port/';
const {compile,compileModule}=createRequire(PORT+'package.json')('svelte/compiler');
let compiled=0,errors=0;
for(const dir of ['app/src/primitives','tools/ui-test']) {
  for(const file of readdirSync(PORT+dir).filter(f=>(f.endsWith('.svelte') || f.endsWith('.svelte.js')) && (dir!=='tools/ui-test' || f.startsWith('primitives')))) {
    const source=readFileSync(PORT+dir+'/'+file,'utf8');
    try {
      const result=file.endsWith('.js')?compileModule(source,{filename:file}):compile(source,{filename:file,generate:'client'});
      const warnings=result.warnings.filter(w=>!w.code.startsWith('a11y'));
      if(warnings.length) console.log('warning',dir+'/'+file,warnings.map(w=>w.code).join(','));
      compiled++;
    } catch(error) { errors++; console.log('ERROR',dir+'/'+file,error.message.split('\n')[0]); }
  }
}
console.log(`compiled ${compiled}, errors ${errors}`);
process.exitCode=errors?1:0;
