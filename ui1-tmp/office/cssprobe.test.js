import {it} from 'vitest';
it('x',async()=>{
  const a=(await import('/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/Editor.module.css')).default;
  const b=(await import('/Volumes/Backup/dsh-rust-port/app/src/ported/packages/experimental/client-ui-office-frame-forwarding/src/client/Editor.module.css')).default;
  (await import('node:fs')).writeFileSync('/Volumes/Backup/dsh-rust-port-checks/ui1-tmp/office/css.txt',JSON.stringify([a.pageGap,b.pageGap,a.viewport,b.viewport]));
});
