import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const base = FACTORY+'/dsh-rust-port-checks/original-841f76d/packages'
const sub = await import(base + '/subagent/subagent/lib/index.js')
const agent = await import(base + '/core/agent/lib/index.js')
const out = {}
const malformedSplice = { type: 'agent/inbox/spliced', data: { target: 'next-turn', start: 0, removedCount: 1, outcome: 'canceled' } }
const malformedAttempt = { type: 'assistant/attempt', data: { turn: 1, step: 1 } }
try { agent.foldConsumedWorkForEvent(undefined, malformedSplice) } catch (e) { out.work = [e.name, e.message] }
try { sub.finalAssistantOutput([malformedAttempt]) } catch (e) { out.output = [e.name, e.message] }
const malformedMsg = { type: 'assistant/message', data: { stream: [], message: {} } }
try { sub.finalAssistantOutput([malformedMsg]) } catch (e) { out.messageNoContent = [e.name, e.message] }
const malformedMsg2 = { type: 'assistant/message', data: { stream: [] } }
try { sub.finalAssistantOutput([malformedMsg2]) } catch (e) { out.messageNoMessage = [e.name, e.message] }
const badRecord = { type: 'assistant/attempt', data: { stream: [{ type: 'text-chunks' }] } }
try { sub.finalAssistantOutput([badRecord]) } catch (e) { out.chunksNoTexts = [e.name, e.message] }
const badChunk = { type: 'assistant/attempt', data: { stream: [{ type: 'chunk' }] } }
try { sub.finalAssistantOutput([badChunk]) } catch (e) { out.chunkNoChunk = [e.name, e.message] }
console.log(JSON.stringify(out, null, 1))
console.log(Object.keys(sub).filter(k => /fold|capture|Output/i.test(k)).join(','))
