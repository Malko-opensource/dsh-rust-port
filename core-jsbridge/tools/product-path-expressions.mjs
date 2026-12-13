import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {nativePathExpressions,nativePathOccupiedRanges,nativePathClaimedJoins} from './native-path-expressions.mjs';
import {independentPathCensus} from './native-path-expressions-proof.mjs';
import {pathProbe} from './native-path-expressions-parity.mjs';
import {referenceBytes} from './reference-values.mjs';

export function isPathOwner(row){
  return (row.track==='runtime'||row.track==='shell')&&row.path.includes('/src/')&&
    row.path.endsWith('.ts')&&!row.path.endsWith('.d.ts')&&row.analysis?.flags.includes('node-path');
}
export function productPathExpressions(sources,projects,existing){
  const occupiedRanges=nativePathOccupiedRanges(sources,existing);
  const claimedJoins=nativePathClaimedJoins(sources,existing);
  const result=nativePathExpressions(sources,{occupiedRanges,claimedJoins,hostDeclarations:projects.declarations,projects:projects.projects});
  const rows=[...result.modules].map(([path,{rust,...row}])=>({path,...row,source:'upstream/path-expressions/'+path}));
  const profileCalls=[
    ['packages/boot/app-boot/src/index.ts','isAbsolute(entry.name)','entry.name','overlay_absolute'],
    ['packages/boot/app-boot/src/compatibility-preflight.ts','isAbsolute(specifier)','specifier','specifier_absolute'],
    ['packages/boot/app-boot/src/compatibility-preflight.ts','!isAbsolute(specifier)','specifier','specifier_relative']
  ];
  const profileModule='runtime/src/native_path_expressions/profile.rs',bindings=[];
  const lines=['use crate::{native_path_ops::Flavor,wire::WireText};'];
  for(const [path,expression,operand,name] of profileCalls){
    const owner=result.modules.get(path),text=sources.get(path)?.toString();
    const hits=owner?.sites.filter(s=>text.slice(...s.range)===expression&&s.operands.length===1&&text.slice(...s.operands[0].range)===operand)??[];
    assert.equal(hits.length,1,'Original profile path expression changed: '+expression);
    const [site]=hits;
    lines.push('pub fn '+name+'(text: &str) -> bool {',
      '    let value = super::'+owner.module+'::'+site.id+'::<std::convert::Infallible>(Flavor::host(), || Ok(WireText(text.encode_utf16().collect())));',
      '    match value { Ok(value) => value, Err(never) => match never {} }','}');
    bindings.push({path,expression,operand,name,id:site.id,range:site.range});
  }
  result.files.set(profileModule,lines.join('\n')+'\n');
  const path='apps/desktop/src/update-coordinator.ts',expression="join(process.resourcesPath, 'app-update.yml')";
  const operand='process.resourcesPath',owner=result.modules.get(path),text=sources.get(path)?.toString();
  const names=owner?.sites.filter(s=>text.slice(...s.range)===expression&&s.operands.length===1&&
    text.slice(...s.operands[0].range)===operand)??[];
  assert.equal(names.length,1,'Original packaged update path expression changed');
  const [site]=names,name='packaged_update_path';
  result.files.set('runtime/src/native_path_expressions/desktop.rs',[
    'use crate::{native_path_ops::Flavor,wire::WireText,workspaces};',
    'use std::path::{Path,PathBuf};',
    'pub fn '+name+'(directory: &Path) -> Result<PathBuf,String> {',
    '    let value = super::'+owner.module+'::'+site.id+'(Flavor::host(), || workspaces::path_units(directory).map(WireText))?;',
    '    workspaces::input_path(&value.0)',
    '}', '',
  ].join('\n'));
  bindings.push({path,expression,operand,name,id:site.id,range:site.range});
  const index='runtime/src/native_path_expressions/mod.rs';
  result.files.set(index,result.files.get(index)+'pub mod profile;\npub mod desktop;\n');
  result.files.set('runtime/examples/path_expressions.rs',pathProbe(rows));
  return {rows,files:result.files,coverage:result.coverage,bindings};
}
export function verifyProductPathExpressions(root,manifest,projects,tracked){
  const sources=new Map(),expected=[];
  for(const row of tracked.values()){
    if(!isPathOwner(row))continue;
    const input={path:row.path,gitBlob:row.blob,source:'upstream/path-expressions/'+row.path};
    expected.push(input);
    sources.set(row.path,referenceBytes(input));
  }
  assert.deepEqual(manifest.pathExpressionInputs,expected);
  const result=productPathExpressions(sources,projects,manifest);
  assert.deepEqual(result.rows,manifest.pathExpressionRows);
  assert.deepEqual(result.coverage,manifest.pathExpressionCoverage);
  assert.deepEqual(result.bindings,manifest.pathExpressionBindings);
  for(const [target,bytes] of result.files)assert.equal(readFileSync(join(root,target),'utf8'),bytes,target);
  return {...result.coverage,...independentPathCensus(result.rows,path=>readFileSync(join(root,path)))};
}
