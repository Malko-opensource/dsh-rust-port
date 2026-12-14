import ts from 'typescript';

const sourcePath = 'packages/client/ui-renderer/src/client/scoped-slots.tsx';

// Keep the original selection and ordering code. Only the returned React nodes
// and the subscription/boundary mechanics need a new presentation runtime.
export function slotDispatch(sources) {
  const source = sources.get(sourcePath);
  if (!source) throw Error('Missing scoped slot renderer');
  const tree = ts.createSourceFile(sourcePath, source.toString(), ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
  function requireShape(value, name) {
    if (!value) throw Error('Unsupported scoped slot source: ' + name);
    return value;
  }
  requireShape(!tree.parseDiagnostics.length, 'TSX parse');
  const nameOf = stmt => ts.isVariableStatement(stmt) && stmt.declarationList.declarations.length === 1
    ? stmt.declarationList.declarations[0].name.getText(tree) : stmt.name?.text;
  const declaration = name => requireShape(tree.statements.find(stmt => nameOf(stmt) === name), name);
  const text = stmt => stmt.getText(tree);
  const body = name => requireShape(declaration(name).body, name).statements;
  const normalized = node => node?.getText(tree).replace(/\s/g, '');
  const slot = body('SlotOutlet');
  const absent = requireShape(slot.find(n => ts.isIfStatement(n) && normalized(n.expression) === 'spec===undefined'), 'unloaded anchor');
  const dispatch = body('renderOutletContent');
  const guarded = requireShape(dispatch.find(n => nameOf(n) === 'guarded'), 'entry boundary');
  const arrow = guarded.declarationList.declarations[0].initializer;
  requireShape(ts.isArrowFunction(arrow) && ts.isBlock(arrow.body), 'guarded callback');
  const guardSetup = arrow.body.statements.slice(0, -1);
  requireShape(guardSetup.map(nameOf).join(',') === 'hasHookContext,hookContext,onEntryError', 'error attribution');
  const branch = name => dispatch.find(n => ts.isIfStatement(n) && normalized(n.expression) === "spec.kind==='" + name + "'");
  const generator = [];
  for (const statement of dispatch) {
    if (statement === guarded) {
      generator.push('const guarded = (' + arrow.parameters.map(text).join(', ') + ') => {',
        ...guardSetup.map(text), "return {kind:'entry',entry,key,owner,hookContext,hasHookContext,onEntryError};", '};');
    } else if (nameOf(statement) === 'slotInjected') {
      requireShape(normalized(statement.declarationList.declarations[0].initializer) === 'cachedSlotInject(spec.inject)', 'injected face');
    } else {
      generator.push(text(statement));
    }
  }
  for (const name of ['single','keyed','chain','hoc']) requireShape(branch(name), name);
  const hoc = body('hocLayer');
  const layerSource = name => text(requireShape(hoc.find(stmt => nameOf(stmt) === name), name));
  function barrier(name) {
    const derivation = declaration(name).members.find(m => nameOf(m) === 'getDerivedStateFromError');
    return 'function '+name+'({children}) { return {kind:"barrier",children,propagate:(error)=>'+
      text(requireShape(derivation?.body, name))+'}; }';
  }
  const errorClass = declaration('SlotErrorBoundary');
  const method = name => requireShape(errorClass.members.find(m => nameOf(m) === name), name);
  const report = method('componentDidCatch');
  const js = [
    "import { SlotAssemblyError } from './ported/packages/client/ui-renderer/src/client/errors.ts';",
    "import { StaleAuthorizationError, SlotOwnershipError } from './client-modules/packages/client/ui-slots/src/client/index.js';",
    "import { element, fragment, SlotOutlet, FactoryOutlet } from './slot-elements.js';",
    ...['factoryRenderCache','factoryChildKits','renderSlotCache','renderSlotChainCache','nextEntryKey','entryKeys','entryKeyOf','ANCHOR_STYLE','renderChainResult','hocLayersFor','hocChains','sameLayers','hocChainFor','composeHocLayers','renderHocContent','HocOutlet'].map(n => text(declaration(n))),
    ...['boundRenderFactorySlot','factoryChildKit','boundRenderSlot','boundRenderSlotChain','HocContentError'].map(n => 'export ' + text(declaration(n))),
    barrier('HocContentBoundary'), barrier('HocOutletBoundary'),
    'function hocLayer(host,slotKey,spec,entry,renderInner) {',
    layerSource('onEntryError'), layerSource('forwardChildren'),
    'return function Layer({owner,children}) {return {kind:"layer",identity:Layer,entry,owner,onEntryError,inner:forwardChildren(owner,children)};};','}',
    'export function reportSlotError(slotKey, onEntryError, error) {',
    ...method('getDerivedStateFromError').body.statements.filter(n => !ts.isReturnStatement(n)).map(text),
    ';(' + 'function(error)' + text(report.body) + ').call({props:{slotKey,onEntryError}}, error);', '}',
    'export function selectSlot(host, {slotKey,ownerProps,opts,declaredInline,moduleName}, scopeBinding) {',
    'const spec = host.specOf(slotKey);', text(absent), ...generator, '}'
  ].join('\n');
  const result = ts.transpileModule(js, {fileName:'slot-dispatch.tsx', reportDiagnostics:true,
    compilerOptions:{target:ts.ScriptTarget.ES2022, module:ts.ModuleKind.ESNext, jsx:ts.JsxEmit.React,
      jsxFactory:'element', jsxFragmentFactory:'fragment', removeComments:true}});
  requireShape(!result.diagnostics?.length, 'lowered dispatch');
  return result.outputText;
}
