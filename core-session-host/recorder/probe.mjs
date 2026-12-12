import { createRequire } from 'node:module'
import { pathToFileURL } from 'node:url'
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const PKG = FACTORY+'/dsh-rust-port-checks/original-841f76d/packages/api/session-controller'
const require = createRequire(PKG + '/package.json')
const load = name => import(pathToFileURL(require.resolve(name)).href)
const { Context, Service } = await load('@deepseek-ai/cordis')
const SessionStore = (await load('@deepseek-ai/dsh-session')).default
const SessionProjectionRegistry = (await load('@deepseek-ai/dsh-session-projection')).default
const SessionQueryEngine = (await load('@deepseek-ai/dsh-session-query')).default
const { HistoryController } = await import(PKG + '/src/history/controller.ts')
console.log(typeof HistoryController, typeof SessionQueryEngine)
