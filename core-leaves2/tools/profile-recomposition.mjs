import ts from 'typescript';
import {rustString} from './contracts.mjs';

export const recomposeSource='packages/boot/app-boot/src/index.ts';
export const recomposeTarget='runtime/src/profile_recomposition_contract.rs';

const compact=node=>node?.getText().replace(/\s+/gu,' ');
function expect(condition,label){
  if(!condition)throw Error('Unsupported profile recomposition '+label);
}

export function profileRecompositionContract(bytes) {
  const source=ts.createSourceFile(recomposeSource,bytes.toString(),ts.ScriptTarget.Latest,true);
  const functions=new Map(source.statements.filter(ts.isFunctionDeclaration).map(node=>[node.name?.text,node]));
  const body=name=>compact(functions.get(name)?.body);
  const recomposition=body('recompose');
  expect(!source.parseDiagnostics.length&&recomposition,'source');
  const entry=recomposition.match(/throw new Error\(`\$\{binName\}([^\x60]+)`\)/u);
  const event=recomposition.match(/ctx\.emit\('([^']+)'\)/u);
  const restart=recomposition.match(/restartReason: '([^']+)'/u);
  const group=body('rowIds')?.match(/row\.group === true \|\| row\.name === '([^']+)'/u);
  const table=body('publish')?.match(/JSON\.stringify\(\[([\w, ]+)\]\)/u);
  const disposed=source.statements.flatMap(st=>ts.isVariableStatement(st)?[...st.declarationList.declarations]:[])
    .find(decl=>decl.name.getText()==='FIBER_DISPOSED')?.initializer;
  expect(entry&&event&&restart&&group&&table&&disposed&&ts.isAsExpression(disposed)&&ts.isNumericLiteral(disposed.expression),'constants');

  const checkpoints=[
    'bootstrapIncludes.get(ctx)','await inactiveEntries(ctx, false)','const previousFibers',
    'await current.computeLatestResolution()', 'const listed = rowIds', 'const dropped =',
    'row.parent.remove(row.options.id)', 'await Promise.allSettled(fibers.map(fiber => fiber.await()))',
    'publish(ctx, successor)', 'prepareProfilePatches(ctx, patches, parentURL, binName)', 'applying = true',
    'entry.update({ config: { ...includeConfig, patches: prepared } })',
    'await resume(ctx, retried.filter(row => row.parent.data === priorData.get(row)))',
    'await Promise.allSettled(previousFibers.map(fiber => fiber.await()))', 'const failures = await inactiveEntries(ctx)',
    'if (requiredIds.includes(failure.id)) return true', "if (failure.outcome.kind === 'pending') return false",
    'if (failure.entry !== undefined && running.includes(failure.entry)) return true',
    'return !previousFailures.some(previous => sameFailure(previous, failure))', 'ctx.emit(',
    'if (!applying && (stopped.length > 0 || running.length > 0))',
    'stopped.toSorted((left, right) => left.index - right.index)', 'group.data.splice(index, 0, options)',
    'await group.create(options)', 'await resume(ctx, running)',
  ];
  let after=0;
  for(const token of checkpoints){
    const found=recomposition.indexOf(token,after);
    expect(found>=after,token);
    after=found+token.length;
  }
  for(const token of [
    'row.parent.tree === tree && composed.has(row.options.id) && !listed.has(row.options.id)',
    '!ids.has(row.parent.ctx.fiber.entry?.options.id as string)',
    'diagnostic: failure.entry === undefined || failure.entry.fiber?.uid ? reloadDiagnostic(failure) : undefined',
    '...withResolution ? [...ctx.loader.entries()].filter(importFailed) : []',
    'if (!(error instanceof ResolutionRestartRequired)) throw error',
  ])expect(recomposition.includes(token),token);
  expect(body('sameFailure')?.includes('previous.entry === failure.entry && previous.fiber === failure.entry?.fiber && previous.options === JSON.stringify(failure.options) && (previous.diagnostic === undefined || previous.diagnostic === reloadDiagnostic(failure))'),'failure identity');
  expect(body('importFailed')?.includes('enabledEntry(entry) && entry.parent.ctx.fiber.uid !== null && (entry.fiber === undefined || entry.fiber.state === FIBER_DISPOSED)'),'failed imports');
  expect(body('resume')?.includes('if (entries.has(row) && !row.fiber?.uid) await row.update({}, false, true)')&&
    body('recomposeProfile')?.includes('recompose(ctx, patches, binName, options, true)')&&
    body('reconcileProfilePatches')?.includes('recompose(ctx, patches, binName, { requiredIds }, false)'),'restart and wrappers');

  const constants={MISSING_ROOT:entry[1],RELOAD_EVENT:event[1],PACKAGE_MOVED:restart[1],GROUP_NAME:group[1]};
  const fields=table[1].split(',').map(name=>name.trim());
  return ['// Generated from the pinned app-boot recomposition policy.',
    ...Object.entries(constants).map(([name,value])=>'pub(super) const '+name+': &str = '+rustString(value)+';'),
    'pub(super) const FIBER_DISPOSED: u8 = '+disposed.expression.text+';',
    'pub(super) const RESOLUTION_FIELDS: &[&str] = &['+fields.map(rustString).join(', ')+'];',''].join('\n');
}
