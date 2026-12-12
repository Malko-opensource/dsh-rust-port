// Transpiles the original's input editor TypeScript (types removed, logic verbatim) into app/src/composer/input/ and
// rewrites its imports to the product's ports. Usage: node transpile.mjs
import {createRequire} from 'node:module';
import {readFileSync, writeFileSync, mkdirSync} from 'node:fs';
import {dirname, relative, resolve} from 'node:path';
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const ORIG = FACTORY+'/dsh-rust-port-checks/original-841f76d';
const ts = createRequire(ORIG + '/package.json')('typescript');
const SRC = ORIG + '/packages/client/ui-conversation/src/client/';
const APP = FACTORY+'/dsh-rust-port/app/src/';
const OUT = APP + 'composer/input/';
const CM = APP + 'client-modules/packages/client/ui-conversation/src/client/';
const PORTED = APP + 'ported/packages/client/ui-conversation/src/client/';
// original module (relative to SRC) -> product file (absolute)
const MAP = {
  'contract/input.ts': CM + 'contract/input.js',
  'contract/draft-editor.ts': CM + 'contract/draft-editor.js',
  'contract/composer-submission.ts': CM + 'contract/composer-submission.js',
  'contract/composer-blocks.ts': CM + 'contract/composer-blocks.js',
  'input/prompt.ts': CM + 'input/prompt.js',
  'input/machine.ts': CM + 'input/machine.js',
  'input/submission-policy.ts': CM + 'input/submission-policy.js',
  'draft.ts': CM + 'draft.js',
  'input/editor/text-ref.ts': CM + 'input/editor/text-ref.js',
  'input/decorations.ts': PORTED + 'input/decorations.ts',
};
const FILES = ['input/facade.ts', 'input/file-intake.ts', 'input/editor/runtime.ts', 'input/editor/projection.ts',
  'input/editor/span-map.ts', 'input/editor/keymap.ts', 'input/editor/command-chip-selection.ts',
  'input/editor/reference-activation.ts', 'input/editor/view-binding.ts',
  'input/editor/chip-node.tsx', 'input/editor/command-chip-node.tsx', 'input/editor/QuoteNode.tsx'];
const outOf = file => OUT + file.replace(/^input\//, '').replace(/\.tsx?$/, '.js');
const PACKAGES = {
  '@deepseek-ai/dsh-client-store': APP + 'ported/packages/client/store/src/index.ts',
};
// Per-file import statement replacements (package barrels the product splits; React faces become Svelte).
const P = APP + 'ported/packages/client/ui-primitives/src/client/';
const STATEMENTS = {
  'input/file-intake.ts': [[/import \{ modalSelector \} from '@deepseek-ai\/dsh-client-ui-primitives\/client';/, `import { modalSelector } from '${APP}primitives/modal-layer.ts';`]],
  'input/editor/view-binding.ts': [[/import \{ focusWithoutRing, isMobileDevice \} from '@deepseek-ai\/dsh-client-ui-primitives\/client';/, `import { focusWithoutRing, isMobileDevice } from '${P}focus.ts';`]],
  'input/editor/QuoteNode.tsx': [[/import \{ QuotePreview \} from '@deepseek-ai\/dsh-client-ui-primitives\/client';/, `import QuotePreview from '${APP}primitives/QuotePreview.svelte';`],
    [/import \{ formatQuoteText \} from '@deepseek-ai\/dsh-client-ui-primitives\/client';/, `import { formatQuoteText } from '${P}markdown/quote-text.ts';`]],
  'input/editor/chip-node.tsx': [[/import \{ ReferenceChip \} from '\.\/ReferenceChip\.tsx';/, `import ReferenceChip from './ReferenceChip.svelte';`]],
  'input/editor/command-chip-node.tsx': [[/import \{ CommandChip \} from '\.\/CommandChip\.tsx';/, `import CommandChip from './CommandChip.svelte';`]],
};
// JSX faces become Svelte decorator descriptors ({component, props}), which DecoratorPortals.svelte mounts into the
// node's host element (the React decorator portal's role).
const POST = {
  'input/editor/command-chip-node.tsx': [['    /** React face rendered into the host element by the decorator portal. */\n    decorate() {\n        return <CommandChip token={this.getTextContent()}/>;',
    '    /** PORT: Svelte face mounted into the host element by DecoratorPortals.svelte. */\n    decorate() {\n        return { component: CommandChip, props: { token: this.getTextContent() } };']],
  'input/editor/chip-node.tsx': [['    /** React face rendered into the host element by the decorator portal. */\n    decorate() {\n        return (<ReferenceChip label={this.__label} appearance={this.__appearance} invalid={this.__invalid}/>);',
    '    /** PORT: Svelte face mounted into the host element by DecoratorPortals.svelte. */\n    decorate() {\n        return { component: ReferenceChip, props: { label: this.__label, appearance: this.__appearance, invalid: this.__invalid } };']],
  'input/editor/QuoteNode.tsx': [[`/** Pure React face of one quote node. */
export function QuoteNodeView({ editor, nodeKey, text, summary, labels }) {
    return (<QuotePreview text={text} summary={summary} removal={{
            label: labels.remove,
            onRemove: () => { editor.dispatchCommand(REMOVE_QUOTE_COMMAND, nodeKey); },
        }}/>);
}`, `/** PORT: the face of one quote node, a Svelte QuotePreview descriptor (was the React QuoteNodeView). */
export function QuoteNodeView({ editor, nodeKey, text, summary, labels }) {
    return { component: QuotePreview, props: { text, summary, removal: {
            label: labels.remove,
            onRemove: () => { editor.dispatchCommand(REMOVE_QUOTE_COMMAND, nodeKey); },
        } } };
}`], ['        return (<QuoteNodeView editor={editor} nodeKey={this.__key} text={this.__text} summary={this.__summary} labels={this.__labels}/>);',
    '        return QuoteNodeView({ editor, nodeKey: this.__key, text: this.__text, summary: this.__summary, labels: this.__labels });']],
};
for (const file of FILES) {
  const source = readFileSync(SRC + file, 'utf8');
  const {outputText} = ts.transpileModule(source, {fileName:file, compilerOptions:{target:ts.ScriptTarget.ES2022,
    module:ts.ModuleKind.ESNext, jsx:ts.JsxEmit.Preserve, verbatimModuleSyntax:false, removeComments:false, useDefineForClassFields:true}});
  let emitted = outputText;
  for (const [pattern, statement] of STATEMENTS[file] ?? []) {
    if (!pattern.test(emitted)) throw new Error(`${file}: statement not found ${pattern}`);
    emitted = emitted.replace(pattern, () => statement.replace(/from '(\/[^']+)'/, (m, abs) => `from '@@${abs}'`));
  }
  for (const [from, to] of POST[file] ?? []) {
    if (!emitted.includes(from)) throw new Error(`${file}: post edit not found ${from}`);
    emitted = emitted.replace(from, to);
  }
  const out = outOf(file);
  const rel = target => { let r = relative(dirname(out), target); if (!r.startsWith('.')) r = './' + r; return r; };
  const text = emitted.replace(/from (['"])([^'"]+)\1/g, (match, quote, spec) => {
    if (spec.startsWith('@@/')) return `from '${rel(spec.slice(2))}'`;
    if (spec.endsWith('.svelte') && spec.startsWith('./')) return match;
    if (PACKAGES[spec]) return `from '${rel(PACKAGES[spec])}'`;
    if (!spec.startsWith('.')) return match;
    const orig = relative(SRC, resolve(dirname(SRC + file), spec));
    if (MAP[orig]) return `from '${rel(MAP[orig])}'`;
    if (FILES.includes(orig)) return `from '${rel(outOf(orig))}'`;
    if (orig.endsWith('.css')) return `from '${rel(PORTED + orig)}'`;
    throw new Error(`${file}: unmapped import ${spec} (${orig})`);
  });
  mkdirSync(dirname(out), {recursive:true});
  writeFileSync(out, `// Port of packages/client/ui-conversation/src/client/${file} @841f76d: logic verbatim (types removed by\n// transpileModule), imports rewritten to the product's ports. Edits after generation are marked "PORT:".\n` + text);
  console.log('wrote', relative(APP, out));
}
