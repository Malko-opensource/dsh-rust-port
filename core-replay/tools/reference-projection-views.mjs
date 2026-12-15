import assert from 'node:assert/strict';
import { mkdtemp, mkdir, writeFile, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { runInNewContext } from 'node:vm';
import { z } from 'zod';
import { evaluateDeclarations } from './reference-declarations.mjs';

export function projectionReference(adapted) {
  const context = { z, zod:z, Config:{}, Service:class { static init=Symbol(); } };
  evaluateDeclarations(adapted, {
    'packages/util/brand/src/index.ts':['brandString','brandNumber'],
    'packages/core/session/src/types.ts':['SessionSeq'],
    'packages/session/session-title/src/index.ts':['titleViewSchema','titleProjectionDefinition'],
    'packages/preset/agent-preset-registry/src/session.ts':['agentPresetSchema','agentPresetProjectionDefinition'],
    'packages/session-query/session-query/src/list-metadata.ts':['sessionListMetadataSchema','applySessionListMetadata','sessionListMetadataDefinition'],
    'packages/core/agent/src/model-selection.ts':['selectionSchema','modelSelectionProjectionDefinition','selectionOfHeader','toSelection','sameModelSelection','sameRoute'],
    'packages/session/session-projection/src/index.ts':['selectedKeys','SessionProjectionRegistry','cursorBefore'],
    'packages/session/session-projection-cache/src/index.ts':['PREDECESSOR_TITLE_KEY','SessionProjectionCache','lifecycleIdentityOf','lifecycleIdentityMatches','predecessorIdentityMatches','currentLifecycleMatches'],
  },context);
  const definitions = runInNewContext('[titleProjectionDefinition,agentPresetProjectionDefinition,sessionListMetadataDefinition,modelSelectionProjectionDefinition]',context);
  const registry = runInNewContext('Object.create(SessionProjectionRegistry.prototype)',context);
  const cache = runInNewContext('Object.create(SessionProjectionCache.prototype)',context);
  cache.ctx = {sessionProjections:registry};
  return {registry,cache,definitions};
}

export async function compareProjectionViews(adapted, runNative) {
  const { DatabaseSync } = await import('node:sqlite');
  const {registry,cache,definitions} = projectionReference(adapted);
  const folder = await mkdtemp(join(tmpdir(), 'projection-views-'));
  try {
    const dir = join(folder, 'session_projcache', 'sessions');
    await mkdir(dir,{recursive:true});
    const file = join(folder,'cache.sqlite');
    const header = {version:4,cwd:'C:\\work',isSeeded:false,createdAt:10};
    const identity = {formatVersion:4,createdAt:10,cwd:header.cwd};
    const row = (ver,seq,val) => ({ver,seq,val});
    const baseline = {
      title:row(1,8,'제목\ud800'), agentPreset:row(1,4,'review'),
      sessionListMetadata:row(1,6,{blank:true,lastPromptAt:12,additional:'drop'}),
      modelSelection:row(3,5,{lastUsed:{provider:'local',model:'m',extra:4},pending:null})
    };
    const cases = [
      {rows:baseline}, {disabled:['@deepseek-ai/dsh-agent-preset-registry'],rows:baseline},
      {disabled:['@deepseek-ai/dsh-session-query-sqlite'],rows:baseline},
      {identity:{...identity,formatVersion:3},rows:baseline},
      {identity:{...identity,formatVersion:5},rows:baseline}, {identity:{...identity,createdAt:11},rows:baseline},
      {rows:{...baseline,title:row(1,0,''),agentPreset:row(2,1,'wrong-version'),
        sessionListMetadata:row(1,1,{blank:false}),unknown:row(1,0,'ignored')}},
      {rows:{title:row(1,7,null),agentPreset:row(1,-1,''),modelSelection:row(3,2,{lastUsed:null,pending:{model:'m',provider:'p',reasoningEffort:'한글'}})}},
      {rows:{modelSelection:row(3,1,{lastUsed:null,pending:{model:'m',provider:'p',reasoningEffort:null}})}},
      {rows:{...baseline,sessionListMetadata:row(1,2,[]),modelSelection:row(3,3,{lastUsed:null,pending:[]})}},
      {rows:{...baseline,modelSelection:row(3,8,JSON.parse('{"lastUsed":null,"extra":true,"pending":{"provider":"p","model":"m","__proto__":{"extra":true}}}'))}},
      {rows:{agentPreset:row(1,-1,null),sessionListMetadata:row(1,2,{blank:false,lastPromptAt:null})}},
    ];
    const db = new DatabaseSync(file);
    try {
      db.exec('PRAGMA user_version=1; CREATE TABLE units(name TEXT PRIMARY KEY,version INTEGER); CREATE TABLE u_session_projcache_sessions(key TEXT PRIMARY KEY,value TEXT);');
      db.prepare('INSERT INTO units VALUES (?,?)').run('session_projcache',5);
      const put = db.prepare('INSERT INTO u_session_projcache_sessions VALUES (?,?)');
      for (const [i,c] of cases.entries()) {
        const id='session-'+i, record={identity:c.identity ?? identity,rows:c.rows};
        await writeFile(join(dir,id+'.json'),JSON.stringify({version:5,record}));
        put.run(id,JSON.stringify(record));
      }
    } finally { db.close(); }
    const inputs = [], expected = [];
    for (const [i,c] of cases.entries()) {
      const id='session-'+i;
      const disabled = new Set(c.disabled ?? []);
      const defs = definitions.filter(d => !(d.key === 'agentPreset' && disabled.has('@deepseek-ai/dsh-agent-preset-registry')) &&
        !(d.key === 'sessionListMetadata' && disabled.has('@deepseek-ai/dsh-session-query-sqlite')));
      registry.registrations = new Map(defs.map(d=>[d.key,{refs:1,def:{...d,wire:{...d.wire,summary:d.wire.summary!==false}}}]));
      registry.summaryKeySet = undefined;
      cache.table = {get:()=>({identity:c.identity ?? identity,rows:c.rows})};
      const h = {...header,id};
      const snapshot = cache.cachedSnapshot(h,registry.summaryKeys()) ?? cache.cachedPredecessorTitle(h);
      for (const [medium,path] of [['json',folder],['sqlite',file]]) {
        inputs.push({medium,path,id,cwd:h.cwd,disabled:c.disabled ?? []});
        expected.push(snapshot ? JSON.parse(JSON.stringify({kind:'cached',...snapshot})) : null);
      }
    }
    assert.deepEqual(runNative(inputs),expected);
    return inputs.length;
  } finally { await rm(folder,{recursive:true,force:true}); }
}

