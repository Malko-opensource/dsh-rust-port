import {it} from 'vitest';
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
it('x',async()=>{
  const a=(await import('../../original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/Editor.module.css')).default;
  const b=(await import('../../../dsh-rust-port/app/src/ported/packages/experimental/client-ui-office-frame-forwarding/src/client/Editor.module.css')).default;
  (await import('node:fs')).writeFileSync(FACTORY+'/dsh-rust-port-checks/ui1-tmp/office/css.txt',JSON.stringify([a.pageGap,b.pageGap,a.viewport,b.viewport]));
});
