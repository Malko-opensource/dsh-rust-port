// Records expected data from the pinned original (run with the original's tsx):
//   ORIG=…/original-841f76d; $ORIG/node_modules/.bin/tsx --tsconfig $ORIG/tsconfig.json record.mjs > pure.json
import {realpathSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
const FACTORY=realpathSync(fileURLToPath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');
const P = FACTORY+'/dsh-rust-port-checks/original-841f76d/packages'
const proj = await import(P + '/team/agent-team/src/projection.ts')
const graph = await import(P + '/team/agent-team/src/task-graph.ts')
const view = await import(P + '/team/agent-team/src/task-view.ts')
const valid = await import(P + '/team/agent-team/src/validation.ts')
const toolTeam = await import(P + '/team/tool-agent-team/src/index.ts')
const schema = await import(P + '/core/tools/src/schema.ts')
const D = proj.teamProjectionDefinition
const cap = (f) => { try { const v = f(); return { ok: v === undefined ? null : v } } catch (e) { return { err: e.message, code: e.code ?? e.name ?? null, violation: e.violation ?? null } } }
const out = {}
const task = (o = {}) => ({ id: 'task-1', revision: 1, subject: 'subject', description: 'description', status: 'pending', blockedBy: [], writeScopes: [], ...o })
const ev = (type, data, seq) => ({ type, data, seq, time: seq })
const tev = (t, seq, teamId = 'team-root', version = 2) => ev('team/task', { version, teamId, task: t }, seq)
const fold = (events, inherited = 0, id = 'team-root') => {
  let s = D.init({ version: 1, id, createdAt: 0, isSeeded: inherited > 0 }, inherited)
  const states = []
  for (const e of events) { s = D.apply(s, e); states.push({ state: s, view: proj.teamProjectionView(s) }) }
  return { final: s, view: proj.teamProjectionView(s), steps: states.map(x => x.view) }
}
// Projection fold scenarios (events as JSON; the Rust test folds the same list).
const scenarios = {
  legacy_then_modes: [tev(task(), 0), ev('team/mode', { enabled: false }, 1), tev(task({ revision: 2, status: 'completed', ownerId: 'child-a', ownerName: 'reviewer/checker' }), 2), ev('team/mode', { enabled: true }, 3), ev('team/mode', { enabled: 'yes' }, 4), ev('team/mode', { enabled: false }, 5)],
  fork_inherited_mode: { inherited: 1, events: [ev('team/mode', { enabled: true }, 0), ev('team/mode', { enabled: true }, 1)] },
  noncontiguous: [tev(task(), 0), tev(task({ revision: 3 }), 1), ev('team/mode', { enabled: false }, 2)],
  begin_at_two: [tev(task({ revision: 2 }), 0)],
  missing_blocker: [tev(task({ blockedBy: ['missing'] }), 0)],
  self_blocker: [tev(task({ blockedBy: ['task-1'] }), 0)],
  repeat_blocker: [tev(task(), 0), tev(task({ id: 'task-2', blockedBy: ['task-1', 'task-1'] }), 1)],
  cycle: [tev(task(), 0), tev(task({ id: 'task-2', blockedBy: ['task-1'] }), 1), tev(task({ revision: 2, blockedBy: ['task-2'] }), 2)],
  deleted_blocker: [tev(task(), 0), tev(task({ id: 'task-2', blockedBy: ['task-1'] }), 1), tev(task({ revision: 2, status: 'deleted' }), 2)],
  nonstandard_id: [tev(task({ id: 'external-task' }), 0)],
  unsafe_numeric_id: [tev(task({ id: 'task-9007199254740992' }), 0)],
  max_safe_id: [tev(task({ id: 'task-9007199254740991' }), 0)],
  bad_blocked_by: [ev('team/task', { version: 2, teamId: 'team-root', task: { ...task(), blockedBy: [42] } }, 0)],
  bad_team_id: [ev('team/task', { version: 2, teamId: 42, task: task() }, 0)],
  extra_key: [ev('team/task', { version: 2, teamId: 'team-root', task: task(), unexpected: true }, 0)],
  extra_task_key: [ev('team/task', { version: 2, teamId: 'team-root', task: { ...task(), extra: 1 } }, 0)],
  empty_owner_name: [ev('team/task', { version: 2, teamId: 'team-root', task: task({ ownerId: 'o', ownerName: '' }) }, 0)],
  empty_owner_id: [ev('team/task', { version: 2, teamId: 'team-root', task: task({ ownerId: '' }) }, 0)],
  owner_name_without_id: [tev(task({ ownerName: 'reviewer' }), 0)],
  zero_revision: [tev(task({ revision: 0 }), 0)],
  float_revision: [tev(task({ revision: 1.5 }), 0)],
  bad_status: [tev(task({ status: 'done' }), 0)],
  empty_id: [tev(task({ id: '' }), 0)],
  null_data: [ev('team/task', null, 0)],
  missing_version: [ev('team/task', { teamId: 'team-root', task: task() }, 0)],
  negative_version: [ev('team/task', { version: -1, teamId: 'team-root', task: task() }, 0)],
  string_version: [ev('team/task', { version: '2', teamId: 'team-root', task: task() }, 0)],
  empty_team_id: [ev('team/task', { version: 2, teamId: '', task: task() }, 0)],
  version_one: [tev(task(), 0, 'team-root', 1), tev(task(), 1)],
  version_one_after_valid: [tev(task(), 0), tev(task(), 1, 'team-root', 1), ev('team/mode', { enabled: false }, 2)],
  foreign_version_one: [tev(task(), 0, 'ancestor', 1)],
  foreign_malformed: [ev('team/task', { version: 2, teamId: 'ancestor', task: { ...task(), subject: 42 } }, 0)],
  retired_records: [tev(task(), 0), ...['team/member', 'team/message/queued', 'team/message/delivered'].flatMap((type, i) => [null, { version: 1, teamId: 'team-root' }, { version: 2, teamId: 'team-root' }].map((data, j) => ev(type, data, 1 + i * 3 + j)))],
  mode_extra_key: [ev('team/mode', { enabled: true, other: 1 }, 0)],
  mode_null: [ev('team/mode', null, 0)],
  mode_after_failure: [ev('team/mode', { enabled: true }, 0), ev('team/mode', { enabled: 'yes' }, 1), ev('team/mode', { enabled: false }, 2), ev('team/mode', { enabled: 'yes' }, 3)],
  catalog_ignored: [ev('subagent/catalog', { version: 0, childId: 'child', childCreatedAt: 0, mode: 'continuable', label: 'x' }, 0)],
  view_mix: [tev(task(), 0), tev(task({ revision: 2, status: 'in_progress', ownerId: 'child-a', writeScopes: ['src'] }), 1), tev(task({ id: 'task-2', blockedBy: ['task-1'], writeScopes: ['src/web'] }), 2), tev(task({ id: 'task-3', status: 'in_progress', ownerId: 'team-root' }), 3), tev(task({ id: 'task-3', revision: 2, status: 'deleted', ownerId: 'team-root' }), 4)],
  overlap_matrix: [tev(task({ status: 'in_progress', ownerId: 'a', writeScopes: ['src'] }), 0), tev(task({ id: 'task-2', status: 'in_progress', ownerId: 'b', writeScopes: ['src/nested'] }), 1), tev(task({ id: 'task-3', status: 'in_progress', ownerId: 'c', writeScopes: ['docs'] }), 2), tev(task({ id: 'task-4', writeScopes: ['srcx', 'src/nested/deep'] }), 3), tev(task({ id: 'task-5', status: 'completed', writeScopes: ['src'] }), 4)],
  ready_chain: [tev(task({ status: 'completed' }), 0), tev(task({ id: 'task-2', blockedBy: ['task-1'] }), 1), tev(task({ id: 'task-3', blockedBy: ['task-2'] }), 2), tev(task({ id: 'task-7' }), 3), tev(task({ id: 'task-4' }), 4)],
}
out.fold = {}
for (const [name, spec] of Object.entries(scenarios)) {
  const events = Array.isArray(spec) ? spec : spec.events
  const inherited = Array.isArray(spec) ? 0 : spec.inherited
  const r = fold(events, inherited)
  out.fold[name] = { inherited, events, final: JSON.parse(JSON.stringify(r.final)), view: r.view, steps: r.steps }
}
// Pure validators.
out.writeScope = ['src', './src', 'src/', 'src//', 'a\\b', '.\\a', '', '.', '..', '/root', 'C:\\root', 'C:root', 'c:', 'a//b', 'a/../b', 'a/./b', './', '././a', 'a/b/', ' a ', 'é/x', '..a', 'a..', '\\\\server'].map(v => [v, cap(() => valid.writeScope(v))])
out.requiredText = [['x', 'subject', 200], ['  x  ', 'subject', 200], [' ', 'subject', 200], ['', 'description', 16384], ['x'.repeat(200), 'subject', 200], ['x'.repeat(201), 'subject', 200], [' ' + 'x'.repeat(200) + ' ', 'subject', 200], ['😀'.repeat(100), 'subject', 200], ['😀'.repeat(101), 'subject', 200], ['\u00a0x\u2003', 'subject', 200], ['\ufeffx', 'subject', 200]].map(([v, f, m]) => [v, f, m, cap(() => valid.requiredText(v, f, m))])
out.graph = [
  [[], task({ blockedBy: ['task-1'] })],
  [[task()], task({ id: 'task-2', blockedBy: ['task-1', 'task-1'] })],
  [[task(), task({ id: 'task-2', blockedBy: ['task-1'] })], task({ revision: 2, blockedBy: ['task-2'] })],
  [[task({ status: 'deleted', blockedBy: ['nope'] })], task({ id: 'task-2' })],
  [[task(), task({ id: 'task-2', blockedBy: ['task-1'] })], task({ id: 'task-3', blockedBy: ['task-2', 'task-1'] })],
  [[task({ blockedBy: ['task-2'] }), task({ id: 'task-2', blockedBy: ['task-3'] })], task({ id: 'task-3', blockedBy: ['task-1'] })],
].map(([current, candidate]) => [current, candidate, cap(() => graph.assertTaskGraphCandidate(current, candidate))])
// Tool definitions through apply() over a recording context.
let included
const sections = []
const fakeCtx = {
  agentTeams: { isEnabled: () => true },
  on: () => () => {},
  effect: (f) => { f() },
  systemPrompt: { section: (s) => sections.push(s), getSectionOrder: (k) => ({ TEAM_POLICY: 600 })[k] },
  tools: { include: (r) => { included = r } },
  agents: { list: () => [] },
}
toolTeam.apply(fakeCtx)
const validArgs = { team_task_create: { subject: 's', description: 'd' }, team_task_list: {}, team_task_get: { task_id: 'task-1' }, team_task_update: { task_id: 'task-1', expected_revision: 1, action: 'claim' } }
out.tools = ['team_task_create', 'team_task_list', 'team_task_get', 'team_task_update'].map(name => {
  const d = included.get(name)
  return { name, description: d.description, parameters: d.parameters, output: d.output.schema, concurrencySafe: d.isConcurrencySafe === undefined ? null : d.isConcurrencySafe(validArgs[name]) }
})
out.policy = { name: sections[0].name, retirement: sections[0].retirement, order: sections[0].order, text: sections[0].text({ agent: {} }), noAgent: sections[0].text({ agent: undefined }) }
// Argument validation messages.
const params = Object.fromEntries(out.tools.map(t => [t.name, t.parameters]))
const { validateJsonSchemaValue } = await import(P + '/core/tools/src/json-schema.ts')
out.args = [
  ['team_task_create', {}], ['team_task_create', { subject: 1, description: 'd' }], ['team_task_create', { subject: 's', description: 'd', blocked_by: 'x' }],
  ['team_task_create', { subject: 's', description: 'd', write_scopes: [1] }], ['team_task_create', { subject: 's', description: 'd', extra: 1 }],
  ['team_task_list', { status: 'deleted' }], ['team_task_list', { cursor: 1.5 }], ['team_task_list', { limit: '1' }], ['team_task_list', { unowned: 'yes' }],
  ['team_task_get', {}], ['team_task_get', { task_id: 3 }],
  ['team_task_update', { task_id: 't', expected_revision: 1, action: 'steal' }], ['team_task_update', { task_id: 't', action: 'claim' }],
  ['team_task_update', { task_id: 't', expected_revision: '1', action: 'claim' }], ['team_task_update', null], ['team_task_update', []],
].map(([name, args]) => [name, args, validateJsonSchemaValue(params[name], args, '')])
process.stdout.write(JSON.stringify(out, null, 1) + '\n')
