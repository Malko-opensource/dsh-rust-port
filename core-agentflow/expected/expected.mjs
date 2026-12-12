import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const P = FACTORY+'/dsh-rust-port-checks/original-841f76d/packages'
const out = {}
const capture = async (f) => { try { return { ok: await f() } } catch (e) { return { err: e.message, code: e.code } } }

// token meter
const est = await import(P + '/llm/token-meter/src/estimate.ts')
out.estimate = {
  msg1: est.estimateMessage({role:'user', content:[{type:'text', text:'hello world, 한글 😀'}]}),
  sys: est.estimateMessage({role:'system', content:[{type:'text', text:'  sys prompt  '},{type:'text', text:''},{type:'image', source:'x'}]}),
  tool: est.estimateMessage({role:'assistant', content:[{type:'reasoning', text:'think'},{type:'tool-call', id:'c1', name:'read', arguments:'{"path":"a"}'}]}),
  img: est.estimateMessage({role:'user', content:[{type:'image', mediaType:'image/png', data:'abcd', offloaded:true}]}),
  tools: est.estimateToolsTokens({tools:[{name:'a', description:'b', parameters:{type:'object'}}]}),
}

// goal fold
const fold = await import(P + '/goal/goal/src/fold.ts')
const snap = (operation, goal, rounds, c, u) => ({kind:'goal/change', version:1, operation, goal, roundsStarted: rounds, createdAt: c, updatedAt: u})
const g1 = {id:'goal-a', revision:1, objective:'Ship it', phase:'active', maxGoalRounds: 3}
const goalEvents = [
  {seq: 1, type:'goal/change', data: snap('create', g1, 0, 10, 10)},
  {seq: 2, type:'user/message', data:{role:'user', content:[], source:{kind:'goal', goalId:'goal-a', revision:1, round:1}, id:'m'}},
  {seq: 3, type:'goal/change', data: snap('pause', {...g1, revision:2, phase:'paused'}, 1, 10, 12)},
  {seq: 4, type:'goal/change', data: snap('resume', {...g1, revision:3, phase:'active'}, 1, 10, 13)},
  {seq: 5, type:'goal/change', data: snap('block', {...g1, revision:4, phase:'blocked', blockedReason:{code:'round-limit', message:'stop'}}, 1, 10, 14)},
]
out.goalFold = await capture(() => { const f = fold.foldGoal(goalEvents); return f })
out.goalDecodeErrors = []
for (const bad of [
  {kind:'goal/change', version:2},
  {kind:'goal/change', version:1, operation:'clear', cleared:{id:'x', revision:2}, clearedAt: 1, extra: 1},
  {kind:'goal/change', version:1, operation:'nope'},
  snap('create', {...g1, objective:' padded '}, 0, 1, 1),
  snap('create', {...g1, phase:'blocked'}, 0, 1, 1),
  snap('create', g1, 0, 5, 1),
  snap('block', {...g1, phase:'blocked', blockedReason:{code:'Bad', message:'m'}}, 0, 1, 1),
]) out.goalDecodeErrors.push((await capture(() => fold.decodeGoalChange(bad))).err ?? null)
out.goalTransitionErrors = []
for (const events of [
  [goalEvents[0], {seq: 2, type:'goal/change', data: snap('create', {...g1, id:'goal-b'}, 0, 11, 11)}],
  [goalEvents[0], {seq: 2, type:'goal/change', data: snap('pause', {...g1, revision:3, phase:'paused'}, 0, 10, 12)}],
  [goalEvents[0], {seq: 2, type:'user/message', data:{source:{kind:'goal', goalId:'goal-a', revision:1, round:2}}}],
  [goalEvents[0], {seq: 2, type:'goal/change', data: snap('resume', {...g1, revision:2}, 0, 10, 12)}],
]) out.goalTransitionErrors.push((await capture(() => fold.foldGoal(events))).err ?? null)

// plan projection
const plan = await import(P + '/plan/plan-mode/src/index.ts')
let ps = plan.planProjectionDefinition.init()
const planStates = []
for (const ev of [
  {type:'command/run', data:{commandId:'c1', name:'plan', args:''}},
  {type:'command/done', data:{commandId:'c1', kind:'success'}},
  {type:'plan/mode', data:{active:true}},
  {type:'command/run', data:{commandId:'c2', name:'plan', args:' off '}},
  {type:'command/done', data:{commandId:'c2', kind:'error'}},
  {type:'command/run', data:{commandId:'c3', name:'plan', args:'off'}},
]) { ps = plan.planProjectionDefinition.apply(ps, ev); planStates.push({...ps, view: plan.planProjectionDefinition.wire.view(ps)}) }
out.planStates = planStates
out.planConfigErrors = []
for (const c of [{}, {section:'  '}, {section:'x', extra:1, other:2}]) out.planConfigErrors.push((await capture(() => plan.resolveConfig(c))).err)

// compaction config
const cfg = await import(P + '/compaction/compaction-basic/src/config.ts')
out.compactConfig = await capture(() => cfg.resolveConfig({}))
out.compactConfigErrors = []
for (const c of [
  {bogus: 1}, {thresholdRatio: 0}, {retainRatio: 0.9}, {retainRatio: 0.1, retainTokens: 5}, {headroomTokens: -1},
  {summarizationProvider: 'a'}, {modelPolicies: {}}, {modelPolicies: [{provider:'p', model:'m'}, {provider:'p', model:'m'}]},
  {modelPolicies: [{provider:'', model:'m'}]}, {auto: 'yes'}, {maxTokens: 1.5},
]) out.compactConfigErrors.push((await capture(() => cfg.resolveConfig(c))).err)
const rc = cfg.resolveConfig({retainTokens: 1000, modelPolicies:[{provider:'p', model:'m', thresholdRatio: 0.5, headroomTokens: 100}]})
out.targetPolicy = [cfg.resolveTargetPolicy(rc, {provider:'p', model:'m'}), cfg.resolveTargetPolicy(rc, {provider:'q', model:'m'})]
out.compactSpecs = []
const base = cfg.resolveTargetPolicy(cfg.resolveConfig({}), {provider:'p', model:'m'})
for (const [w, r] of [[1000000, 65536], [128000, 0], [100, 200], [70000, 4000], [131072, 8192]]) {
  out.compactSpecs.push(await capture(() => cfg.resolveCompactSpec(base, w, r)))
}

// pruner
const pr = await import(P + '/compaction/compaction-tool-result-pruner/src/index.ts')
const prc = await import(P + '/compaction/compaction-tool-result-pruner/src/config.ts')
const pruner = { config: prc.resolveConfig({thresholdChars: 60, headChars: 10, tailChars: 5}), measureContent: pr.ToolResultPruner.prototype.measureContent }
const prune = (blocks) => pr.ToolResultPruner.prototype.pruneContent.call(pruner, blocks)
out.prune = [
  prune([{type:'text', text:'a'.repeat(30)}, {type:'image', data:'x'}, {type:'text', text:'😀'.repeat(40)}]),
  prune([{type:'text', text:'short'}]),
  prune([{type:'text', text:'0123456789'}, {type:'text', text:'b'.repeat(50)}, {type:'text', text:'tail!'}]),
]
out.pruneConfigErrors = []
for (const c of [{x:1}, {thresholdChars: 0}, {headChars: -1}, {thresholdChars: 10}]) out.pruneConfigErrors.push((await capture(() => prc.resolveConfig(c))).err)

// summarizer framing
const sm = await import(P + '/compaction/compaction-basic/src/summarizer.ts')
out.frame = sm.frameSummary([{type:'text', text:'S'}])

console.log(JSON.stringify(out, null, 1))
