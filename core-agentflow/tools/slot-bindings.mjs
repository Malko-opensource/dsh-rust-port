import ts from 'typescript';
import { clientValueSource } from './client-values.mjs';

const dir = 'packages/client/ui-renderer/src/client/';
export function slotBindings(sources) {
  function declarations(file, names) {
    const source = sources.get(dir + file);
    if (!source) throw Error('Missing slot binding source: ' + file);
    const tree = ts.createSourceFile(file, source.toString(), ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
    const remaining = new Set(names.split(' ')), lines = [];
    for (const stmt of tree.statements) {
      const name = ts.isVariableStatement(stmt) && stmt.declarationList.declarations.length === 1
        ? stmt.declarationList.declarations[0].name.text : stmt.name?.text;
      if (remaining.delete(name)) lines.push(stmt.getText(tree).replace(/^export /,''));
    }
    if (tree.parseDiagnostics.length || remaining.size) throw Error('Unsupported slot bindings in '+file+': '+[...remaining].join(', '));
    return lines;
  }
  return clientValueSource([
    "import { standardHookPropName } from './client-modules/packages/client/ui-slots/src/client/index.js';",
    "import { SlotAssemblyError } from './ported/packages/client/ui-renderer/src/client/errors.ts';",
    "import { snapshot, bindSnapshotSelector } from './sidebar-snapshot.js';",
    "import { scopeAreaProvider } from './factory-scope.js';",
    "import { boundRenderFactorySlot, factoryChildKit, boundRenderSlot, boundRenderSlotChain } from './slot-dispatch.js';",
    ...declarations('bindings.tsx', 'observableHook hookCache absentSource maybeObservableHook useAbsentSnapshot keyedHookCall keyedObservableHook NO_DEFAULT_KEY keyedHookCache identity absentKeyedHook'),
    ...declarations('scoped-slots.tsx', 'rootInjectCache sessionInjectCache sessionMaybeInjectCache EMPTY_INJECTED_PROPS runInject bindInjectSources slotInjectCache EMPTY_SLOT_INJECT cachedSlotInject bindSlotHookFactories cachedRootInject cachedSessionInject cachedSessionMaybeInject localeSeatCache localeSeat rootStandardCache sessionStandardCache sessionMaybeStandardCache materializeStandardBinding standardProps'),
    ...declarations('scoped-slots.tsx','factoryKit assertNoPropOverlap'),
    'export {factoryKit,standardProps,assertNoPropOverlap,runInject};',
    'export function entryBindings(host,entry,spec,binding) {',
    'const standard=standardProps(spec.scope,snapshot(host.root),binding);',
    'const store=host.storeOf(entry,spec.scope==="root" || binding?.key === undefined ? undefined : binding);',
    'const props={...standard,renderFactorySlot:boundRenderFactorySlot(entry)};',
    'if (entry.locale !== undefined) { const locale=host.locale; if (!locale) throw new SlotAssemblyError("Missing locale for "+entry.locale); snapshot(locale); props.t=localeSeat(locale,entry.locale); }',
    'if (store) { props.useStore=observableHook(store); props.actions=store.actions; }',
    'if (entry.children) { props.renderSlot=boundRenderSlot(host,entry); if(Object.values(entry.children).some(s=>s.kind==="chain")) props.renderSlotChain=boundRenderSlotChain(host,entry); }',
    'const injected=spec.scope==="root" ? cachedRootInject(entry,store?.actions) : spec.scope==="session" ? cachedSessionInject(entry,binding,store?.actions) : cachedSessionMaybeInject(entry,binding,store?.actions);',
    'const slot=cachedSlotInject(spec.inject);',
    'return {props:{...props,...injected,...slot.props},factories:slot.slotHookFactories,standard};','}',
    'export function contextualBindings(slotKey,bindings,context,present) {',
    'if (!bindings.factories) return EMPTY_INJECTED_PROPS;',
    'if (!present) throw new SlotAssemblyError("slot \'"+slotKey+"\' has contextual injected Hooks but no hookContext");',
    'return bindSlotHookFactories(bindings.factories,bindings.standard,context);','}'
  ].join('\n'));
}
