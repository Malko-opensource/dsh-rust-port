import ts from 'typescript';
import {browserModule} from './browser-declarations.mjs';
import {statisticsTable} from './statistics-table.mjs';
import {segmentSource,statisticsView} from './statistics-view.mjs';

const src = 'packages/experimental/client-ui-stats/src/client/';
const out = 'app/src/statistics/';
const retained = '../client-modules/' + src;
const runtime = {
  index: {
    './locales.ts': retained+'locales.js',
    './stats-definition.ts':'./stats-definition.js',
    './stats-preferences.ts':retained+'stats-preferences.js',
    './stats-snapshot-builder.ts':'./stats-snapshot-builder.js',
    './StatsView.tsx':'./StatsView.svelte',
  },
  'stats-definition': {
    './stats-fold.ts': './stats-fold.js',
    './stats-compaction.ts': retained + 'stats-compaction.js',
    './stats-event.ts': retained + 'stats-event.js',
  },
  'stats-fold': {
    '@deepseek-ai/dsh-llm/message': '../transcript-prompts/text.js',
    '@deepseek-ai/dsh-llm/assistant-stream': '../transcript-feedback/stream-usage.js',
    './stats-usage.ts': retained + 'stats-usage.js',
  },
  'stats-aggregate': {
    './stats-fold.ts': './stats-fold.js',
    './stats-usage.ts': retained + 'stats-usage.js',
  },
  'stats-snapshot-builder': {
    './stats-aggregate.ts': './stats-aggregate.js',
    './stats-definition.ts': './stats-definition.js',
  },
};
const typeOwners = {
  '@deepseek-ai/cordis': '../ported/vendor/cordis/src/index.js',
  '@deepseek-ai/dsh-client-ui-conversation/client': '../client-types/packages/client/ui-conversation/src/client/index.js',
  '@deepseek-ai/dsh-api-session-controller/client': '../client-modules/packages/api/session-controller/src/client/contract/events.js',
  '@deepseek-ai/dsh-attachment': '../gateway/declarations/packages/attachment/attachment/src/index.js',
  '@deepseek-ai/dsh-llm': '../gateway/declarations/packages/llm/llm/src/index.js',
  '@deepseek-ai/dsh-tool-registry-ptc/types': '../client-types/packages/core/tool-registry-ptc/src/types.js',
  './stats-contract.ts': retained + 'stats-contract.js',
  './locales.ts': retained + 'locales.js',
  ...Object.fromEntries(['locale','ui-session','ui-renderer'].map(pkg=>['@deepseek-ai/dsh-client-'+pkg+'/client','../client-types/packages/client/'+pkg+'/src/client/index.js'])),
};
const table = src+'StatsTable.tsx', view = src+'StatsView.tsx';
export const statisticsSources = [...Object.keys(runtime).map(name => src + name + '.ts'), table, view, segmentSource];
export function statisticsTargets(path) {
  if (path===table) return ['table.js','CopyButton.svelte','controls.js','Thumbnail.svelte'].map(n=>out+n);
  if (path===view || path===segmentSource) return [out+(path===view?'StatsView':'SegmentedControl')+'.svelte'];
  return statisticsSources.includes(path) ? ['.js', '.d.ts'].map(ext => out + path.slice(src.length, -3) + ext) : [];
}
function declaration(tree) {
  let input = tree.text;
  if (tree.fileName===src+'index.ts') {
    // Isolated emit needs the inferred mutable string-array type made explicit.
    const inject = tree.statements.filter(ts.isVariableStatement).flatMap(st=>[...st.declarationList.declarations]).find(d=>d.name.getText(tree)==='inject');
    if (!inject || inject.type || !ts.isArrayLiteralExpression(inject.initializer) || !inject.initializer.elements.every(ts.isStringLiteral)) throw Error('Unknown Statistics injection contract');
    input = input.slice(0,inject.name.end)+': string[]'+input.slice(inject.name.end);
  }
  const result = ts.transpileDeclaration(input, {fileName: tree.fileName, compilerOptions: {
    isolatedDeclarations: true, declaration: true, target: ts.ScriptTarget.ES2022,
  }});
  if (result.diagnostics.length) throw Error(ts.flattenDiagnosticMessageText(result.diagnostics[0].messageText, '\n'));
  // isolated declarations erase type-only activation imports. Preserve their module augmentations.
  const activations = tree.statements.filter(st => ts.isImportDeclaration(st) && st.importClause?.isTypeOnly &&
    st.importClause.namedBindings && ts.isNamedImports(st.importClause.namedBindings) && !st.importClause.namedBindings.elements.length);
  const text = [...activations.map(st => st.getText(tree)), result.outputText].join('\n');
  const decl = ts.createSourceFile('stats.d.ts', text, ts.ScriptTarget.Latest, true);
  let linked = text;
  for (const st of [...decl.statements].reverse()) {
    if (!(ts.isImportDeclaration(st) || ts.isExportDeclaration(st)) || !st.moduleSpecifier) continue;
    const spec = st.moduleSpecifier;
    if (!Object.hasOwn(typeOwners, spec.text)) throw Error('Unlinked Statistics declaration ' + spec.text);
    linked = linked.slice(0, spec.getStart(decl)) + JSON.stringify(typeOwners[spec.text]) + linked.slice(spec.end);
  }
  return linked;
}
export function statisticsFiles(sources) {
  const files = new Map();
  for (const [name, imports] of Object.entries(runtime)) {
    const path = src + name + '.ts';
    const tree = ts.createSourceFile(path, sources.get(path).toString(), ts.ScriptTarget.ES2022, true);
    const [js, types] = statisticsTargets(path);
    files.set(js, browserModule(tree, {target:js, imports,svelteDefaults:name==='index'?{'./StatsView.tsx':'StatsView'}:{}}));
    files.set(types, declaration(tree));
  }
  for (const [path,text] of statisticsTable(table,sources.get(table))) files.set(path,text);
  for (const [path,name] of [[view,'StatsView'],[segmentSource,'SegmentedControl']]) files.set(out+name+'.svelte',statisticsView(path,sources.get(path),name));
  return files;
}
