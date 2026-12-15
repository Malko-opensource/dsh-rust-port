import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {resolve} from 'node:path';
import test from 'node:test';
import {compile, parse} from 'svelte/compiler';
import ts from 'typescript';
import {languageRow, languageRowSource, languageRowTarget} from './language-row.mjs';

test('the pinned LanguageRow lowers to the product component with its locale and store types', () => {
  const original = readFileSync('upstream/client/' + languageRowSource);
  const hash = createHash('sha1').update(`blob ${original.length}\0`).update(original).digest('hex');
  assert.equal(hash, '4f6f81fae69f95f03ba8191b018c9509dcb39a93');
  const view = readFileSync(languageRowTarget, 'utf8');
  assert.equal(view, languageRow(original.toString()));
  for (const generate of ['client', 'server']) {
    assert.deepEqual(compile(view, {filename: languageRowTarget, generate}).warnings, []);
  }

  const {instance, fragment} = parse(view, {modern: true});
  const expressions = [];
  // The row has one lexical scope, including the parameterless menu anchor snippet.
  function collect(node) {
    if (!node || typeof node !== 'object') return;
    if (node.type === 'ExpressionTag') {
      const {start, end} = node.expression;
      expressions.push(`void (${view.slice(start, end)});`);
      return;
    }
    for (const value of Object.values(node)) {
      if (Array.isArray(value)) value.forEach(collect);
      else collect(value);
    }
  }
  collect(fragment);

  const filename = resolve(languageRowTarget + '.ts');
  const script = [
    view.slice(instance.content.start, instance.content.end),
    ...expressions,
    "// @ts-expect-error the locale seat rejects foreign dictionary keys",
    "t('language.missing');",
    "// @ts-expect-error the selector only sees the language row state",
    "useStore(state => state.missing);",
    "// @ts-expect-error the injected callback accepts locale ids",
    "setLocale(42);",
  ].join('\n');
  const options = {
    strict: true, skipLibCheck: true, noEmit: true, allowImportingTsExtensions: true,
    module: ts.ModuleKind.ESNext, moduleResolution: ts.ModuleResolutionKind.Bundler,
    target: ts.ScriptTarget.ES2022, types: ['svelte', 'node'],
  };
  const host = ts.createCompilerHost(options);
  const readSource = host.getSourceFile;
  host.getSourceFile = (file, ...args) => file === filename
    ? ts.createSourceFile(file, script, options.target, true)
    : readSource(file, ...args);
  const diagnostics = ts.getPreEmitDiagnostics(ts.createProgram([filename], options, host));
  assert.equal(ts.formatDiagnosticsWithColorAndContext(diagnostics, host), '');
});
