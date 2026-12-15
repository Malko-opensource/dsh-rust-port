import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { mkdir, mkdtemp, readFile, realpath, rm, stat, symlink, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join, posix, win32 } from 'node:path';
import { runInNewContext } from 'node:vm';
import { evaluateDeclarations } from './reference-declarations.mjs';

export async function compareFirstWorkspace(adapted, runNative) {
  const base = await mkdtemp(join(tmpdir(), 'workspace-first-'));
  try {
    const existing = join(base, '기존 Documents'), link = join(base, 'Workspace');
    await mkdir(existing);
    await writeFile(join(existing, 'keep.txt'), 'untouched');
    await symlink(existing, link, 'junction');
    const fresh = join(base, '새 프로필', 'nested', 'default-workspace');
    const prepare = (path, sessions, lookupError) => ({op:'prepare',path,sessions,lookupError});
    const cases = [
      {steps:[prepare(fresh,[true]), prepare(fresh,[false,true]), prepare(fresh,[], 'lookup unavailable'),
        prepare('relative'), prepare(fresh), prepare(link,[true]), {op:'delete'}, prepare(fresh)]},
      {steps:[prepare(link), prepare(existing), {op:'delete'}, prepare(link)]},
      {steps:[{op:'create',path:existing},{...prepare(fresh),missingService:true},prepare(fresh),{op:'delete'},prepare(fresh),
        {...prepare(existing),missingService:true}]}
    ];
    const context = {process,posix,win32,realpath,mkdir,stat,randomUUID,
      Service:class { static init=Symbol(); constructor(ctx) { this.ctx=ctx; } }};
    evaluateDeclarations(adapted, {
      'packages/util/brand/src/index.ts':['brandString'],
      'packages/workspace/workspace/src/paths.ts':['fullyQualifiedWorkspacePath','defaultWorkspaceTitle','realpathNormalize'],
      'packages/workspace/workspace/src/entity.ts':['WorkspaceEntity'],
      'packages/workspace/workspace/src/index.ts':['WorkspaceRegistry']
    },context);
    const WorkspaceRegistry = runInNewContext('WorkspaceRegistry',context);
    const native = runNative(cases);
    let steps = 0;
    for (const [i, scenario] of cases.entries()) {
      let checks, sessions, lastId, missingService;
      const registry = new WorkspaceRegistry({
        get: () => missingService ? undefined : ({list: () => []}),
        sessionPersistence:{list:async () => sessions[checks++] ? [{header:{}}] : []}
      });
      const records = new Map();
      registry.table = {put:async (id,row)=>records.set(id,row), delete:async id=>records.delete(id), get:id=>records.get(id)};
      registry.state = {initialized:true,workspaceIds:[],archivedSessionIds:[],pinnedSessionIds:[]};
      registry.global = {set:async () => {}};
      const expected = [];
      for (const step of scenario.steps) {
        checks = 0;
        sessions = step.sessions ?? [];
        missingService = step.missingService;
        let lookups = 0, result;
        try {
          if (step.op === 'delete') result = {deleted:await registry.delete(lastId)};
          else {
            const row = step.op === 'create' ? await registry.create(step.path) : await registry.initializeDefault(async () => {
              lookups++;
              if (step.lookupError) throw Error(step.lookupError);
              return step.path;
            });
            result = row ? {title:row.title,path:row.path,sessionIds:[...row.sessionIds],reused:row.id===lastId} : null;
            if (row) lastId = row.id;
          }
        } catch (error) { result = {error:error.message}; }
        expected.push({result,checks,lookups});
      }
      assert.deepEqual(native[i][0], expected);
      assert.deepEqual(native[i][1], expected);
      steps += expected.length;
    }
    assert.equal(await readFile(join(existing,'keep.txt'),'utf8'),'untouched');
    return {scenarios:cases.length,backends:2,steps};
  } finally { await rm(base,{recursive:true,force:true}); }
}

