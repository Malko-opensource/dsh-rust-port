import ts from 'typescript';
import {createHash} from 'node:crypto';
import {clientValueSource} from './client-values.mjs';

const base = 'packages/client/ui-renderer/src/client/';
export const rendererPaths = [base+'renderer.ts', base+'document-viewport.ts', base+'index.ts'];

function source(sources, path) {
  const tree = ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true);
  if (tree.parseDiagnostics.length) throw Error('Invalid renderer source ' + path);
  return tree;
}

export function rendererLifecycle(sources) {
  const [owner,viewport,entry] = rendererPaths.map(path => source(sources,path));
  // These React hydration and error-boundary operations have a Svelte-specific
  // implementation. Require a review when their executable behavior changes.
  const handoff = owner.statements.filter(s => ts.isFunctionDeclaration(s));
  const fingerprint = createHash('sha256').update(clientValueSource(handoff.map(s=>s.getText(owner)).join('\n'))).digest('hex');
  if (fingerprint !== '662973490963a4bbc462e463fe2bbe0f61608f3970bf1d3b4609d70c0aaaa1ff') throw Error('Unreviewed boot handoff ' + fingerprint);
  const clazz = owner.statements.find(s => ts.isClassDeclaration(s) && s.name?.text === 'UiRenderer');
  const mount = clazz?.members.find(n => ts.isMethodDeclaration(n) && n.name.getText(owner) === 'mount');
  const build = 'buildRenderApp({ ctx: this.ctx })';
  if (mount?.parameters.length !== 1 || mount.getText(owner).split(build).length !== 2) throw Error('Unsupported renderer mount');
  // Keep the original lifecycle class including all cleanup ordering. The optional
  // factory adapts callers mounting an explicit Svelte component into the same root.
  const offset = mount.parameters.end - clazz.getStart(owner);
  const original = clazz.getText(owner);
  const lifecycle = (original.slice(0,offset) + ', app = undefined' + original.slice(offset))
    .replace(build,'app ?? ' + build);
  if (!lifecycle.includes('new DocumentStyles(page.head, this.ctx.modules)')) throw Error('Unreviewed document styles owner');
  const withStyles = lifecycle.replace('constructor(private readonly ctx: Context) {}',
    'constructor(private readonly ctx: Context, private readonly styleModules = ctx.modules) {}')
    .replace('new DocumentStyles(page.head, this.ctx.modules)', 'new DocumentStyles(page.head, this.styleModules)');
  if (!withStyles.includes('styleModules = ctx.modules')) throw Error('Unreviewed renderer context owner');
  const host = [
    "import {mountApp, createDocumentPortal, bindRendererDisposal} from './renderer-host.js';",
    "import {bindDocumentViewport} from './renderer-viewport.js';",
    "import {buildRenderApp} from './slot-assembly.js';",
    "import {DocumentStyles} from './client-modules/packages/client/ui-renderer/src/client/styles/document-styles.js';",
    "import {RootErrorCapture} from './client-modules/packages/client/ui-renderer/src/client/root-errors.js';",
  ];
  const apply = entry.statements.find(s => ts.isFunctionDeclaration(s) && s.name?.text === 'apply');
  const statements = apply?.body?.statements;
  if (statements?.length !== 4 || statements[0].getText(entry) !== 'const slots = new SlotRegistry(ctx)'
      || statements[1].getText(entry) !== 'slots.install(createSlotRenderer())'
      || statements[2].getText(entry) !== 'const renderer = new UiRenderer(ctx)'
      || !statements[3].getText(entry).startsWith('ctx.effect(function* ()')) throw Error('Unsupported renderer installation');
  const originalDisposal = '() => { renderer.dispose() }';
  const serviceLifetime = statements[3].getText(entry);
  if (serviceLifetime.split(originalDisposal).length !== 2) throw Error('Unsupported renderer service disposal');
  const install = 'export function installRenderer(ctx, renderSlots, styleModules = ctx.modules) {ctx.slots.install(renderSlots);\n'
    + 'const renderer = new UiRenderer(ctx, styleModules);\n'
    + 'const dispose = bindRendererDisposal(ctx, renderer);\n'
    + serviceLifetime.replace(originalDisposal, 'dispose') + '\n}';
  const inject = entry.statements.find(statement => ts.isVariableStatement(statement) &&
    statement.declarationList.declarations.some(declaration => declaration.name.getText(entry) === 'inject'));
  if (!inject || !ts.isArrayLiteralExpression(inject.declarationList.declarations[0].initializer) ||
      inject.declarationList.declarations[0].initializer.elements.some(item => !ts.isStringLiteral(item)))
    throw Error('Unsupported renderer injection');
  const plugin = [
    "import {SlotRegistry} from './client-modules/packages/client/ui-renderer/src/client/registry.js';",
    "import {installRenderer} from './renderer-lifecycle.js';",
    "import {RendererModules} from './renderer-modules.js';",
    "import {mountTheme} from './theme-styles.ts';",
    "import RootOutlet from './RootOutlet.svelte';",
    "export {SlotRegistry};",
    clientValueSource(inject.getText(entry)).trimEnd(),
    "export function apply(ctx) {",
    "  new SlotRegistry(ctx);",
    "  const styles = new RendererModules(ctx.modules);",
    "  ctx.effect(() => mountTheme(styles), 'ui-renderer: packaged theme');",
    "  installRenderer(ctx, {",
    "    renderRoot(registry, owner) { return {component:RootOutlet, props:{registry,owner}}; }",
    "  }, styles);",
    "}",
    "",
  ].join('\n');
  const helpers = viewport.statements.filter(n => !ts.isImportDeclaration(n));
  const definitions = clientValueSource(helpers.map(n => n.getText(viewport)).join('\n'));
  if (!definitions.includes('export function bindDocumentViewport(') || !definitions.includes('export function documentViewport('))
    throw Error('Incomplete renderer viewport');
  return {
    plugin,
    lifecycle:host.join('\n') + '\n' + clientValueSource(withStyles+'\n'+install),
    viewport:"import {bindSnapshotSelector} from './sidebar-snapshot.js';\n" + definitions,
  };
}
