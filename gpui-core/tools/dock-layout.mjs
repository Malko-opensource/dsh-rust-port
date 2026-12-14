import ts from 'typescript';
import {posix} from 'node:path';

const kit = 'packages/client/ui-dockkit/src/client/';
const components = kit + 'components/';
export const dockPaths = {
  layout: components + 'TabLayout.tsx',
  panel: components + 'TabPanel.tsx',
  surface: components + 'DockSurface.tsx',
  pointer: components + 'pointer.ts',
  floats: components + 'FloatLayer.tsx',
  view: 'packages/client/ui-sidebar-right/src/client/session-view.ts',
  sidebar: 'packages/client/ui-sidebar-right/src/client/shell/SidebarRight.tsx',
};

function parse(path, sources) {
  const file = ts.createSourceFile(path, sources.get(path).toString(), ts.ScriptTarget.Latest, true,
    path.endsWith('.tsx') ? ts.ScriptKind.TSX : ts.ScriptKind.TS);
  if (file.parseDiagnostics.length) throw Error('Invalid dock source: ' + path);
  return file;
}

function one(nodes, description) {
  if (nodes.length !== 1) throw Error('Unsupported dock source: ' + description);
  return nodes[0];
}

function fn(file, name) {
  return one(file.statements.filter(n => ts.isFunctionDeclaration(n) && n.name?.text === name), name);
}

function variable(scope, name) {
  const declarations = scope.statements.flatMap(n => ts.isVariableStatement(n) ? [...n.declarationList.declarations] : []);
  return one(declarations.filter(n => n.name.getText() === name), name);
}

function descendants(node, match) {
  const matches = [];
  function walk(n) {
    if (match(n)) matches.push(n);
    ts.forEachChild(n, walk);
  }
  walk(node);
  return matches;
}

function argHook(node, name) {
  if (!ts.isCallExpression(node) || node.expression.getText() !== name || !node.arguments.length)
    throw Error('Expected ' + name + ' hook');
  return node.arguments[0];
}

function constLine(scope, name) { return 'const ' + variable(scope, name).getText() + ';'; }
function emit(fnNode) { return (fnNode.modifiers?.some(m => m.kind === ts.SyntaxKind.ExportKeyword) ? '' : 'export ') + fnNode.getText(); }
function js(text) {
  return ts.transpileModule(text, {compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}}).outputText;
}
function jsxValue(scope, name, tag) {
  const item = one(descendants(scope, n => ts.isJsxAttribute(n) && n.name.getText() === name &&
    n.parent.parent.tagName?.getText() === tag), tag + '.' + name);
  if (!ts.isJsxExpression(item.initializer) || !item.initializer.expression) throw Error('Missing JSX expression ' + name);
  return item.initializer.expression;
}

function layoutPolicy(files) {
  const {layout, sidebar, panel} = files;
  const strip = fn(panel,'TabStrip').body;
  const keyHandler = one(descendants(strip, n => ts.isVariableDeclaration(n) && n.name.getText() === 'onKeyDown'), 'chip key handler');
  const keyBody = keyHandler.initializer.getText().replace('event.nativeEvent.isComposing','event.isComposing');
  const layoutEffects = functionName => fn(panel,functionName).body.statements.filter(s =>
    ts.isExpressionStatement(s) && s.expression.expression?.getText() === 'useLayoutEffect').map(s=>argHook(s.expression,'useLayoutEffect').body);
  const [fade] = layoutEffects('useStripScrollFades');
  const [offset, align] = layoutEffects('useActiveChipInView');
  const grid = fn(layout,'TabLayout').body, host = fn(layout,'TabHost').body;
  const sortMap = one(descendants(grid, n => ts.isCallExpression(n) && ts.isPropertyAccessExpression(n.expression) &&
    n.expression.name.text === 'map' && n.expression.expression.getText().startsWith('Object.values(state.tabs).sort(')), 'keyed tab sort');
  const branch = one(host.statements.filter(n => ts.isExpressionStatement(n) && n.expression.expression?.getText() === 'useLayoutEffect'), 'tab focus effect');
  const focusEffect = argHook(branch.expression,'useLayoutEffect');
  const paint = one(descendants(host, n => ts.isConditionalExpression(n) &&
    n.whenTrue.getText().startsWith('<TabBody ')), 'body mount condition');
  if (jsxValue(grid,'key','TabHost').getText() !== 'tab.id') throw Error('Unsupported tab host key');
  const guard = one(grid.statements.filter(ts.isIfStatement), 'root shape guard');
  const focusTab = variable(grid,'tabCallbacks').initializer.properties.find(n => n.name?.getText() === 'onFocusTab').initializer;
  return js([
    ...['chipToFocus','selects','hiddenSides','jumpTo'].map(n=>fn(panel,n).getText()),constLine(panel,'STRIP_FADE'),
    'export function observeStrip(box)'+fade.getText(),
    'export function keepStripOffset(box,paneId,offsets)'+offset.getText(),
    'export function alignStrip(box,paneId,activeTabId,offsets,placed,chips)'+align.getText(),
    'export function chipHandlers(state,pane,callbacks,chips){',
    constLine(strip,'activate'),constLine(strip,'focusChip'),
    'return {activate,key:tabId=>'+keyBody+'}; }',
    `import {getNode,getPane,findTabPane,floatRect} from './client-modules/${kit}engine/tree.js';`,
    `import {findPaneContentTab} from './client-modules/${kit}index.js';`,
    "import {GUIDE_KIND,isContentTab,pageAddress} from './client-modules/packages/client/ui-sidebar-right/src/client/contract/seed.js';",
    ...['intentsFor','retainsBody','guideIn'].map(name => emit(fn(sidebar,name))),
    'export function tabLayout(state,preview){', constLine(grid,'root'),guard.getText(),
    ...['panes','sizes','columns'].map(name => constLine(grid,name)),
    'const hosts = ' + sortMap.expression.expression.getText() + '.map(tab => {',
    constLine(sortMap.arguments[0].body,'pane'),
    'return {tab,pane,column:' + jsxValue(grid,'column','TabHost').getText() + '}; });',
    'return {root,columns,hosts,panes}; }',
    'export function hostState(state,pane,tab,active,keepMounted){',
    ...['floating','selected','visible','retained'].map(name => constLine(host,name)),
    'return {floating,selected,visible,retained}; }',
    'export function bodyMounted(visited,retained,active,selected){return ' + paint.condition.getText() + ';}',
    'export function floatPlacement(state,pane,floating,floats){',
    ...['lifted','rect','depth'].map(name => constLine(host,name)),
    'return {lifted,rect,depth}; }',
    'export function syncTabFocus(host,visible,tab,focusRequest)' + focusEffect.body.getText(),
    'export function selectTab(state,focusRequest,callbacks){return ' + focusTab.getText() + ';}',
  ].join('\n'));
}

function gestures(files) {
  const {floats,pointer,surface} = files;
  const drag = fn(floats,'useFloatGestures').body;
  const gesture = fn(pointer,'useGesture').body;
  const dock = fn(surface,'Surface').body;
  const imports = new Map();
  for (const file of [floats,surface]) for (const decl of file.statements.filter(ts.isImportDeclaration)) {
    const path = decl.moduleSpecifier.text;
    if (!path.startsWith('../engine/') && path !== './measure.ts') continue;
    if (decl.importClause?.isTypeOnly) continue;
    const local = path.startsWith('../') ? kit+path.slice(3) : components+path.slice(2);
    const target = path === '../engine/spring.ts' ? './ported/'+local : './client-modules/'+local.replace(/\.ts$/,'.js');
    const names = imports.get(target) ?? new Set();
    for (const name of decl.importClause.namedBindings.elements) if (!name.isTypeOnly) names.add(name.getText());
    imports.set(target,names);
  }
  const effect = one(drag.statements.filter(n => ts.isExpressionStatement(n) && n.expression.expression?.getText() === 'useEffect'),'float resize effect');
  const cancel = variable(drag,'cancelSettling').initializer;
  if (!ts.isPropertyAccessExpression(cancel) || cancel.name.text !== 'current') throw Error('Unsupported settling ref');
  const watchFits = dock.statements.filter(n => ts.isExpressionStatement(n) && n.expression.expression?.getText() === 'useLayoutEffect');
  if (watchFits.length !== 2) throw Error('Unsupported dock measurement effects');
  const styles = fn(floats,'floatStyle');
  const cb = variable(dock,'callbacks').initializer;
  const members = ['onTabPressed','onDividerPressed'].map(name => one(cb.properties.filter(p => p.name?.getText() === name),name).getText());
  const floatReturned = one(drag.statements.filter(ts.isReturnStatement),'float gesture API');
  return js([
    "import {onMount,onDestroy,untrack} from 'svelte';",
    ...[...imports].map(([path,names])=>'import {'+[...names].join(',')+"} from '"+path+"';"),
    ...['capturePointer','followPointer'].map(n => emit(fn(pointer,n))),
    'export function useGesture(reset){const inFlight = {current:undefined};',
    'onDestroy(' + argHook(gesture.statements[1].expression,'useEffect').body.getText() + ');',
    one(gesture.statements.filter(ts.isReturnStatement),'gesture entry').getText(),'}',
    ...['draggedRect','sameRect','raised','floatBounds','reducedMotion','sampleDrawn','releaseVelocity'].map(n=>fn(floats,n).getText()),
    constLine(floats,'VELOCITY_WINDOW_MS'),emit(styles),
    'export function createFloatGestures(readState,readIntents){',
    'let livePreview=$state.raw(undefined); let liveBounds=$state.raw(floatBounds());',
    'const setPreview=v=>{livePreview=v}; const setBounds=v=>{liveBounds=v};',
    'const area={current:untrack(()=>liveBounds)}, latest={get current(){return readState()}}, settling={current:undefined};',
    constLine(drag,'begin'),
    'const cancelSettling='+argHook(cancel.expression,'useRef').getText()+';',
    'onMount('+argHook(effect.expression,'useEffect').getText()+');',
    ...['frame','settle'].map(n => constLine(drag,n)),
    'return () => {const state=readState(), intents=readIntents(), preview=livePreview, bounds=liveBounds;',
    ...['raise','rectOf','drag'].map(n => constLine(drag,n)),floatReturned.getText(),'}; }',
    ...['NO_PREVIEW','SIZE_TOLERANCE'].map(n=>constLine(surface,n)),
    ...['hitTest','draggedSizes','sameSizes'].map(n=>fn(surface,n).getText()),
    'export function createDockGestures(readRoot,readState,readOptions){',
    'const surface={get current(){return readRoot() ?? null}}; let preview=$state.raw(NO_PREVIEW), fits=$state.raw(new Map());',
    'const setPreview=v=>{preview=v}; const setFits=f=>{fits=untrack(()=>f(fits))}; const hideSplitWhenBlocked=false;',
    constLine(dock,'begin'),
    ...['withSurface','remeasure'].map(n=>'const '+n+'='+argHook(variable(dock,n).initializer,'useCallback').getText()+';'),
    '$effect(()=>{readState(); readOptions().canSplit; const root=surface.current; if (!root) return;',
    ...watchFits.map(s=>'const '+(s===watchFits[0]?'fallback':'observe')+'='+argHook(s.expression,'useLayoutEffect').getText()+';'),
    'fallback(); return observe(); });',
    'return ()=>{const state=readState();const {canSplit,intents,minPaneFraction,dropZones}=readOptions();',
    constLine(dock,'splitBlock'),'return {preview,fits,splitBlock,'+members.join(',')+'};};}',
  ].join('\n'));
}

function sessionLifetime(view) {
  const cls=one(view.statements.filter(n=>ts.isClassDeclaration(n) && n.name?.text === 'SidebarSessionView'),'sidebar session view');
  const member = name => one(cls.members.filter(n=>n.name?.getText()===name),name).getText();
  const dispose=member('dispose');
  if (!dispose.includes('this.reference.release()')) throw Error('Unknown session release');
  return js([
    'export class DockSessionLifetime {',
    ...['tabs','mounts','retired','disposed'].map(member),
    'constructor(onTabRelease,onDispose,releaseScope){Object.assign(this,{onTabRelease,onDispose,releaseScope});}',
    ...['hasRetainedTabs','retainTab','mount','retire'].map(member),
    dispose.replace('this.reference.release()', 'this.releaseScope()'),'}'
  ].join('\n'));
}

export function dockLayoutAdapters(sources) {
  const files = Object.fromEntries(Object.entries(dockPaths).map(([key,path])=>[key,parse(path,sources)]));
  const pointerPath = 'app/src/client-modules/'+dockPaths.pointer.replace(/\.ts$/,'.js');
  const pointerDeclaration = ts.transpileDeclaration(files.pointer.text,{fileName:dockPaths.pointer,
    compilerOptions:{isolatedDeclarations:true,declaration:true},reportDiagnostics:true});
  if (pointerDeclaration.diagnostics?.length) throw Error('Unsupported pointer interface');
  const pointerExports = files.pointer.statements.filter(n=>ts.isFunctionDeclaration(n) &&
    n.modifiers?.some(m=>m.kind === ts.SyntaxKind.ExportKeyword)).map(n=>n.name.text);
  if (pointerExports.join(',') !== 'capturePointer,followPointer,useGesture') throw Error('Unsupported pointer exports');
  const target='app/src/dock-gestures.svelte.js';
  return {
    'app/src/dock-session-lifetime.js':sessionLifetime(files.view),
    'app/src/dock-layout.js':layoutPolicy(files), [target]:gestures(files),
    [pointerPath]:'export {'+pointerExports.join(', ')+"} from '"+posix.relative(posix.dirname(pointerPath),target)+"';\n",
    [pointerPath.replace(/\.js$/,'.d.ts')]:pointerDeclaration.outputText,
  };
}
