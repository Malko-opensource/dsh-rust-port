import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {runInNewContext} from 'node:vm';
import test from 'node:test';
import ts from 'typescript';
import {desktopUpdateJournal,journalMain,journalSource,journalTarget} from './desktop-update-journal.mjs';

const read=path=>readFileSync(new URL('../'+path,import.meta.url),'utf8');
test('update journal regenerates the fixed record vocabulary and guards the flush and opt-in rules',()=>{
  const original=read('upstream/adapters/'+journalSource),main=read('upstream/adapters/'+journalMain);
  assert.equal(desktopUpdateJournal(original,main),read(journalTarget));
  assert.match(desktopUpdateJournal(original,main.replace('process.env.DSH_DESKTOP_UPDATE_JOURNAL_DIR','process.env.TEST_JOURNAL')),
    /DIRECTORY_ENV: &str = "TEST_JOURNAL"/u);
  assert.throws(()=>desktopUpdateJournal(original.replace('flush: true','flush: false'),main),/persistence/);
});

test('pinned update projection truncates state and whitelists error codes without copying private fields',()=>{
  const original=read('upstream/adapters/'+journalSource);
  const tree=ts.createSourceFile(journalSource,original,ts.ScriptTarget.Latest,true);
  const nodes=tree.statements.filter(node=>ts.isVariableStatement(node)||ts.isFunctionDeclaration(node));
  const script='(()=>{'+nodes.map(node=>node.getText().replace(/^export\s+/u,'')).join('\n')+'\nreturn desktopUpdateJournalState;})()';
  const project=runInNewContext(ts.transpileModule(script,{compilerOptions:{module:ts.ModuleKind.None}}).outputText);
  const data=input=>JSON.parse(JSON.stringify(project(input)));
  assert.deepEqual(data({phase:'downloading',version:'1.1.0',percent:48.9,private:'permit'}),
    {phase:'downloading',targetVersion:'1.1.0',percent:48});
  assert.deepEqual(data({phase:'error',failedOperation:'download',message:'ENOSPC and ETIMEDOUT with private permit',percent:49}),
    {phase:'error',failedOperation:'download',errorCode:'ETIMEDOUT'});
});
