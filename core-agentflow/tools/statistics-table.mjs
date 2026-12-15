import ts from 'typescript';
import {posix} from 'node:path';
import {popupTree} from './popup-hooks.mjs';
import {lowerMarkdownView} from './markdown-views.mjs';
import {timedFeedbackButton} from './tsx-projections-timed-buttons.mjs';

const src = 'packages/experimental/client-ui-stats/src/client/';
const dir = 'app/src/statistics/';
const rendered = 'app/src/markdown/generated/';
const css = {spec:'./stats.module.css',target:'../ported/' + src + 'stats.module.css'};
const roots = ['COLUMNS','defaultTurnOpen','EMPTY_STEP_VIEW','stepRows','moreRows','TotalsRow','TableButton',
  'ContextCell','MetricCells','metricsCells','TimeCell','scopeMarkers','turnDidCell','totalSpan','isTimeRunning','LOAD_OLDER_THRESHOLD', 'turnRows','createViewState'];
// Keep complete local definitions reached by the selected table rows, even
// when a callback reads a sibling function or a constant through shorthand.
export function statisticsTable(path, input) {
  const tree = popupTree(path, input);
  const options = {noResolve:true,noLib:true,jsx:ts.JsxEmit.Preserve};
  const host = ts.createCompilerHost(options);
  host.getSourceFile = filename => filename === path ? tree : undefined;
  const checker = ts.createProgram([path], options, host).getTypeChecker();
  const bindings = new Map(), byName = new Map(), selected = new Set(), imported = new Set();
  function track(id, declaration) {
    const sym = checker.getSymbolAtLocation(id);
    if (sym) { bindings.set(sym, declaration); byName.set(id.text, declaration); }
  }
  for (const st of tree.statements) {
    if (ts.isImportDeclaration(st)) {
      if (st.importClause?.name) track(st.importClause.name, st.importClause.name);
      for (const b of st.importClause?.namedBindings?.elements ?? []) track(b.name, b);
    } else if (ts.isFunctionDeclaration(st) && st.name) track(st.name, st);
    else if (ts.isVariableStatement(st) && st.declarationList.declarations.length === 1 &&
      st.declarationList.flags & ts.NodeFlags.Const) track(st.declarationList.declarations[0].name, st);
  }
  const copy = byName.get('CopyButton'), thumb = byName.get('PromptImageThumb');
  function visit(st) {
    if (selected.has(st)) return;
    selected.add(st);
    if (st === copy) return;
    function read(node) {
      if (ts.isIdentifier(node)) {
        const sym = ts.isShorthandPropertyAssignment(node.parent) ? checker.getShorthandAssignmentValueSymbol(node.parent) : checker.getSymbolAtLocation(node);
        const decl = bindings.get(sym);
        if (decl && decl !== st) {
          if (ts.isFunctionDeclaration(decl) || ts.isVariableStatement(decl)) visit(decl);
          else imported.add(decl);
        }
      }
      ts.forEachChild(node, read);
    }
    read(st);
  }
  for (const name of roots) {
    if (!byName.has(name)) throw Error('Missing Statistics table member ' + name);
    visit(byName.get(name));
  }
  if (!selected.has(copy)) throw Error('Statistics detail row no longer owns its copy control');
  const button = timedFeedbackButton(tree, copy, {writer:{name:'writeText',receiver:'clipboard',argument:'clipboardValue'},css});
  let thumbnail;
  const pieces = [];
  for (const st of tree.statements) {
    if (ts.isImportDeclaration(st)) {
      const spec = st.moduleSpecifier.text, clause = st.importClause;
      const named = clause?.namedBindings?.elements?.filter(e => imported.has(e)).map(e => e.getText(tree)) ?? [];
      if (spec === 'react' || !named.length && !imported.has(clause?.name)) continue;
      if (spec === '@deepseek-ai/dsh-client-ui-primitives/client') {
        if (named.join() !== 'HoverCard,ImageLightbox,MarkdownText') throw Error('Unmapped Statistics primitive');
        pieces.push('const {HoverCard,ImageLightbox}=widgetNames;');
        pieces.push('import {MarkdownText} from "./stats-markdown.ts";');
      } else if (named.length) pieces.push('import {' + named.join(',') + '} from ' + JSON.stringify(spec) + ';');
      else pieces.push(st.getText(tree));
    } else if (st === thumb) {
      const [image, attempt, effect, ...render] = st.body.statements;
      const setup = effect.expression;
      if (image.declarationList?.declarations[0]?.name.getText(tree) !== '[image, setImage]' ||
        attempt.declarationList?.declarations[0]?.name.getText(tree) !== '[attempt, setAttempt]' ||
        !ts.isCallExpression(setup) || setup.expression.getText(tree) !== 'useEffect' ||
        setup.arguments[1].getText(tree).replace(/\s/g,'') !== '[attachment,loadImage,attempt]') throw Error('Unmapped Statistics image subscription');
      const [first,second]=[image,attempt].map(stmt=>stmt.declarationList.declarations[0].initializer);
      if (![first,second].every(i=>ts.isCallExpression(i)&&i.expression.getText(tree)==='useState'&&i.arguments.length===1)) throw Error('Unknown thumbnail state allocation');
      thumbnail = `<script>
  import {untrack} from 'svelte';
  import Nodes from '../markdown/Nodes.svelte';
  let props = $props();
  let image = $state.raw(${first.arguments[0].getText(tree)}), attempt = $state(${second.arguments[0].getText(tree)});
  const setImage = value => { image = value; };
  const setAttempt = update => { attempt = update(attempt); };
  $effect(() => {
    const {attachment, loadImage, load} = props;
    void attempt;
    return untrack(() => load(attachment, loadImage, setImage));
  });
</script>
<Nodes node={props.render(props, image, setImage, setAttempt)} />
`;
      const captured = st.parameters[0].name.getText(tree);
      pieces.push('import {Thumbnail} from "./stats-thumb.ts";',
        'function PromptImageThumb(props) {return <Thumbnail {...props} render={renderThumbnail} load={subscribeThumbnail} />;}',
        'function subscribeThumbnail(attachment,loadImage,setImage){return ('+setup.arguments[0].getText(tree)+')();}',
        'function renderThumbnail('+captured+',image,setImage,setAttempt){'+render.map(n=>n.getText(tree)).join('\n')+'}');
    } else if (st === copy) pieces.push('import {CopyButton} from "./stats-controls.ts";');
    else if (selected.has(st)) pieces.push(st.getText(tree).replace(/^export\s+/u, ''));
  }
  pieces.push('export {' + roots.join(',') + '};');
  const values = new Map([
    [src+'stats-markdown.ts', rendered+'MarkdownText.js'],
    [src+'stats-format.ts','app/src/ported/'+src+'stats-format.ts'],
    [src+'stats-fold.ts',dir+'stats-fold.js'], [src+'stats-aggregate.ts',dir+'stats-aggregate.js'],
    [src+'stats-usage.ts','app/src/client-modules/'+src+'stats-usage.js'],
  ]);
  const controls = new Map(['./stats-controls.ts','./stats-thumb.ts'].map(spec=>[spec,{target:dir+'controls.js',names:new Set(['CopyButton','Thumbnail'])}]));
  const js = lowerMarkdownView(path, pieces.join('\n'), s => {throw Error('Unlinked Statistics table import ' + s);}, {values,controls});
  // The common JSX lowering emits imports relative to its Markdown output directory.
  const output = ts.createSourceFile('table.js', js, ts.ScriptTarget.ES2022, true, ts.ScriptKind.JS);
  let linked = js;
  for (const st of [...output.statements].reverse()) {
    if (!ts.isImportDeclaration(st)) continue;
    const spec = st.moduleSpecifier, resolved = posix.join(rendered, spec.text);
    let dest = posix.relative(dir, resolved);
    if (!dest.startsWith('.')) dest = './' + dest;
    linked = linked.slice(0,spec.getStart(output)) + JSON.stringify(dest) + linked.slice(spec.end);
  }
  if (!thumbnail) throw Error('Missing Statistics thumbnail render');
  return new Map([[dir+'Thumbnail.svelte',thumbnail],[dir+'table.js',linked],[dir+'CopyButton.svelte',button],
    [dir+'controls.js','export {default as CopyButton} from "./CopyButton.svelte";\nexport {default as Thumbnail} from "./Thumbnail.svelte";\n']]);
}
