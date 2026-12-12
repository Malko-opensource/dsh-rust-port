import {test,expect} from 'vitest';
test('probe',async()=>{
  const m=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/test-support/client-runtime/src/assembly/modules.ts');
  let err;
  try { await m.loadPluginModules({roster:{rows:[{name:'@deepseek-ai/dsh-typert-registry'}]}}); } catch(e){ err=String(e); }
  process.stderr.write('PROBE '+err+'\n');
});
