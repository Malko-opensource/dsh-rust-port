import { workspaceWriteSid, tempWriteSid } from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/sandbox/sandbox-windows-acl/src/workspace-sid.ts'
import { quoteArg, buildCommandLine } from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/subprocess/win32-process/src/process.ts'
import * as abi from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/sandbox/sandbox-windows-acl/src/win32-abi.ts'
import { createHash } from 'node:crypto'
const ws = ['C:\\Users\\dev\\project', 'C:\\work\\ünïcödé dir', '/projects/current', '']
console.log(JSON.stringify({
  workspace: ws.map(w => [w, workspaceWriteSid(w)]),
  temp: ws.map(w => [w, tempWriteSid(w)]),
  quote: ['', 'plain', 'with space', 'a"b', 'tail\\', 'tail\\ x', 'C:\\path with\\', 'back\\\\"slash', '\t', 'x\\"y z'].map(a => [a, quoteArg(a)]),
  cmd: buildCommandLine('C:\\Program Files\\node.exe', ['-e', 'console.log("hi")', '']),
  grantMask: abi.GRANT_MASK,
  lock: ['C:\\Users\\Dev\\Project', 'C:\\ÄÖ\\Straße'].map(p => [p, createHash('sha256').update(p.toLowerCase()).digest('hex').slice(0, 16)]),
}, null, 1))
