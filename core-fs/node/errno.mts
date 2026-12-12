import { resolveLocalTarget, probe, readWholeText } from '../../original-841f76d/packages/fs/fs-local/src/fsio.ts'
import { symlinkSync, writeFileSync, chmodSync, mkdirSync, rmSync } from 'node:fs'
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const dir = FACTORY+'/dsh-rust-port-checks/core-fs/node/errno-work'
rmSync(dir, { recursive: true, force: true }); mkdirSync(dir)
symlinkSync(dir + '/loop-b', dir + '/loop-a'); symlinkSync(dir + '/loop-a', dir + '/loop-b')
writeFileSync(dir + '/locked.txt', 'x'); chmodSync(dir + '/locked.txt', 0)
const out: unknown[] = []
const run = async (f: () => Promise<unknown>) => { try { out.push(await f()) } catch (e: any) { out.push({ name: e.name, code: e.code, message: e.message }) } }
await run(() => resolveLocalTarget(dir, 'loop-a'))
await run(() => resolveLocalTarget(dir, 'loop-a/child.txt'))
await run(() => probe(dir + '/loop-a'))
await run(async () => readWholeText(await resolveLocalTarget(dir, 'locked.txt')))
console.log(JSON.stringify(out))
