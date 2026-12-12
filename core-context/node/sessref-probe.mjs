const A='/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/context/session-reference/src/';
for (const f of ['uri.ts','projection.ts','spill.ts','index.ts']) {
  try { const m = await import(A+f); console.log(f, Object.keys(m)) } catch (e) { console.log(f, 'ERR', e.message.slice(0,300)) }
}
