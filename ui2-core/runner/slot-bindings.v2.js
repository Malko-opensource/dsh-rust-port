import { standardHookPropName } from './client-modules/packages/client/ui-slots/src/client/index.js';
import { SlotAssemblyError } from './ported/packages/client/ui-renderer/src/client/errors.ts';
import { snapshot, bindSnapshotSelector } from './sidebar-snapshot.js';
import { scopeAreaProvider } from './factory-scope.js';
import { boundRenderFactorySlot, factoryChildKit, boundRenderSlot, boundRenderSlotChain } from './slot-dispatch.js';
function observableHook(source) {
    let hook = hookCache.get(source);
    if (hook === undefined) {
        hook = bindSnapshotSelector(source);
        hookCache.set(source, hook);
    }
    return hook;
}
const hookCache = new WeakMap();
const absentSource = {
    getSnapshot: () => undefined,
    subscribe: () => () => { },
};
function maybeObservableHook(source) {
    if (source !== undefined)
        return observableHook(source);
    return useAbsentSnapshot;
}
function useAbsentSnapshot(_selector, _equal) {
    observableHook(absentSource)(() => undefined);
    return undefined;
}
function keyedHookCall(defaultKey, keyOrSelector, second, equal) {
    if (typeof keyOrSelector !== 'string') {
        return {
            key: defaultKey,
            member: undefined,
            selector: keyOrSelector,
            equal: second,
        };
    }
    if (typeof second === 'string')
        return { key: keyOrSelector, member: second, selector: undefined, equal: undefined };
    return { key: keyOrSelector, member: undefined, selector: second, equal };
}
function keyedObservableHook(source, defaultKey) {
    if (source === undefined)
        return absentKeyedHook;
    let hooks = keyedHookCache.get(source);
    if (hooks === undefined) {
        hooks = new Map();
        keyedHookCache.set(source, hooks);
    }
    const cacheKey = defaultKey ?? NO_DEFAULT_KEY;
    let hook = hooks.get(cacheKey);
    if (hook === undefined) {
        hook = (keyOrSelector, second, equal) => {
            const call = keyedHookCall(defaultKey, keyOrSelector, second, equal);
            const resolved = call.key === undefined
                ? undefined
                : call.member === undefined ? source(call.key) : source(call.key, call.member);
            const useValue = observableHook(resolved ?? absentSource);
            return useValue(call.selector ?? identity, call.equal);
        };
        hooks.set(cacheKey, hook);
    }
    return hook;
}
const NO_DEFAULT_KEY = Symbol('no default key');
const keyedHookCache = new WeakMap();
const identity = (value) => value;
const absentKeyedHook = (keyOrSelector, second, equal) => {
    const call = keyedHookCall(undefined, keyOrSelector, second, equal);
    return observableHook(absentSource)(call.selector ?? identity, call.equal);
};
const rootInjectCache = new WeakMap();
const sessionInjectCache = new WeakMap();
const sessionMaybeInjectCache = new WeakMap();
const EMPTY_INJECTED_PROPS = {};
function runInject(entry, binding, actions) {
    const inject = entry.inject;
    if (!inject)
        return EMPTY_INJECTED_PROPS;
    const args = [];
    if (binding !== undefined)
        args.push(binding.key);
    if (actions !== undefined)
        args.push(actions);
    return bindInjectSources(inject(...args));
}
function bindInjectSources(face) {
    const sources = face['hooks'];
    const keyedSources = face['keyedHooks'];
    if (sources === undefined && keyedSources === undefined)
        return face;
    const { hooks: _hooks, keyedHooks: _keyedHooks, ...rest } = face;
    const bound = rest;
    for (const [name, source] of Object.entries((sources ?? {}))) {
        const hookName = standardHookPropName(name);
        bound[hookName] = observableHook(source);
    }
    for (const [name, source] of Object.entries((keyedSources ?? {}))) {
        const hookName = standardHookPropName(name);
        bound[hookName] = keyedObservableHook(source);
    }
    return bound;
}
const slotInjectCache = new WeakMap();
const EMPTY_SLOT_INJECT = { props: EMPTY_INJECTED_PROPS };
function cachedSlotInject(face) {
    if (face === undefined)
        return EMPTY_SLOT_INJECT;
    let bound = slotInjectCache.get(face);
    if (bound !== undefined)
        return bound;
    const definitions = face['hooks'];
    if (definitions === undefined) {
        bound = { props: face };
        slotInjectCache.set(face, bound);
        return bound;
    }
    const { hooks: _hooks, ...rest } = face;
    const props = rest;
    let factories;
    for (const [name, definition] of Object.entries(definitions)) {
        const hookName = standardHookPropName(name);
        if (typeof definition === 'function') {
            factories ??= {};
            factories[name] = definition;
        }
        else {
            props[hookName] = observableHook(definition);
        }
    }
    bound = factories === undefined
        ? { props }
        : { props, slotHookFactories: factories };
    slotInjectCache.set(face, bound);
    return bound;
}
function bindSlotHookFactories(factories, standard, hookContext) {
    const hooks = {};
    for (const [name, factory] of Object.entries(factories)) {
        const hookName = standardHookPropName(name);
        hooks[hookName] = factory(standard, hookContext);
    }
    return hooks;
}
function cachedRootInject(entry, actions) {
    let props = rootInjectCache.get(entry);
    if (!props) {
        props = runInject(entry, undefined, actions);
        rootInjectCache.set(entry, props);
    }
    return props;
}
function cachedSessionInject(entry, binding, actions) {
    let perBinding = sessionInjectCache.get(entry);
    if (!perBinding) {
        perBinding = new WeakMap();
        sessionInjectCache.set(entry, perBinding);
    }
    let props = perBinding.get(binding);
    if (!props) {
        props = runInject(entry, binding, actions);
        perBinding.set(binding, props);
    }
    return props;
}
function cachedSessionMaybeInject(entry, binding, actions) {
    let perBinding = sessionMaybeInjectCache.get(entry);
    if (!perBinding) {
        perBinding = new WeakMap();
        sessionMaybeInjectCache.set(entry, perBinding);
    }
    let props = perBinding.get(binding);
    if (!props) {
        props = runInject(entry, binding, actions);
        perBinding.set(binding, props);
    }
    return props;
}
const localeSeatCache = new WeakMap();
function localeSeat(face, ns) {
    let perNs = localeSeatCache.get(face);
    if (!perNs) {
        perNs = new Map();
        localeSeatCache.set(face, perNs);
    }
    const revision = face.getSnapshot().revision;
    const cached = perNs.get(ns);
    if (cached && cached.revision === revision)
        return cached.t;
    const bound = face.bind(ns);
    const t = (key, params) => bound(key, params);
    perNs.set(ns, { revision, t });
    return t;
}
const rootStandardCache = new WeakMap();
const sessionStandardCache = new WeakMap();
const sessionMaybeStandardCache = new WeakMap();
function materializeStandardBinding(binding, optional, defaultKey) {
    const standard = { ...binding.props };
    for (const [name, source] of Object.entries(binding.hooks)) {
        if (source === undefined && !optional) {
            throw new SlotAssemblyError(`strict standard hook '${name}' has no source`);
        }
        standard[standardHookPropName(name)] = optional
            ? maybeObservableHook(source)
            : observableHook(source);
    }
    for (const [name, source] of Object.entries(binding.keyedHooks)) {
        if (source === undefined && !optional) {
            throw new SlotAssemblyError(`strict keyed standard hook '${name}' has no source resolver`);
        }
        standard[standardHookPropName(name)] = keyedObservableHook(source, defaultKey);
    }
    return standard;
}
function standardProps(scope, rootBinding, scopeBinding) {
    let root = rootStandardCache.get(rootBinding);
    if (root === undefined) {
        root = materializeStandardBinding(rootBinding, false);
        rootStandardCache.set(rootBinding, root);
    }
    if (scope === 'root')
        return root;
    if (scopeBinding === undefined)
        throw new SlotAssemblyError(`scope '${scope}' rendered without a standard-source binding`);
    const cache = scope === 'session' ? sessionStandardCache : sessionMaybeStandardCache;
    let perScope = cache.get(rootBinding);
    if (perScope === undefined) {
        perScope = new WeakMap();
        cache.set(rootBinding, perScope);
    }
    let standard = perScope.get(scopeBinding);
    if (standard !== undefined)
        return standard;
    standard = {
        ...materializeStandardBinding(rootBinding, false, scopeBinding.key),
        ...materializeStandardBinding(scopeBinding, scope === 'session-maybe'),
    };
    perScope.set(scopeBinding, standard);
    return standard;
}
function assertNoPropOverlap(owner, provided, received) {
    for (const name of Object.keys(received)) {
        if (Object.hasOwn(provided, name)) {
            throw new SlotAssemblyError(`${owner} received duplicate prop '${name}'`);
        }
    }
}
function factoryKit(host, definition, rootBinding, scopeBinding, occurrence) {
    const standard = standardProps(definition.scope, rootBinding, scopeBinding);
    const registrationKit = { renderFactorySlot: boundRenderFactorySlot(definition) };
    if (definition.locale !== undefined) {
        const face = host.locale;
        if (face === undefined) {
            throw new SlotAssemblyError(`factory declares locale namespace '${definition.locale}' but no locale face is installed`);
        }
        registrationKit['t'] = localeSeat(face, definition.locale);
    }
    const scoped = scopeBinding?.key === undefined ? undefined : scopeBinding;
    const store = host.factoryStoreOf(definition, scoped, occurrence);
    if (store !== undefined) {
        registrationKit['useStore'] = observableHook(store);
        registrationKit['actions'] = store.actions;
    }
    const childKit = factoryChildKit(host, definition, definition);
    if (childKit !== undefined) {
        registrationKit['renderSlot'] = childKit.renderSlot;
        if (childKit.renderSlotChain !== undefined)
            registrationKit['renderSlotChain'] = childKit.renderSlotChain;
    }
    if (definition.children !== undefined) {
        if (Object.values(definition.children).some(spec => spec.scope !== 'root')) {
            const sessionAdapter = host.scope('session');
            if (sessionAdapter === undefined) {
                throw new SlotAssemblyError("factory declares a session child without an installed 'session' scope adapter");
            }
            registrationKit['SessionProvider'] = scopeAreaProvider(sessionAdapter);
        }
    }
    return { kit: { ...standard, ...registrationKit }, registrationKit, actions: store?.actions };
}
export { factoryKit, standardProps, assertNoPropOverlap, runInject };
export function entryBindings(host, entry, spec, binding) {
    const standard = standardProps(spec.scope, snapshot(host.root), binding);
    const store = host.storeOf(entry, spec.scope === "root" || binding?.key === undefined ? undefined : binding);
    const props = { ...standard, renderFactorySlot: boundRenderFactorySlot(entry) };
    if (entry.locale !== undefined) {
        const locale = host.locale;
        if (!locale)
            throw new SlotAssemblyError("Missing locale for " + entry.locale);
        snapshot(locale);
        props.t = localeSeat(locale, entry.locale);
    }
    if (store) {
        props.useStore = observableHook(store);
        props.actions = store.actions;
    }
    if (entry.children) {
        props.renderSlot = boundRenderSlot(host, entry);
        if (Object.values(entry.children).some(s => s.kind === "chain"))
            props.renderSlotChain = boundRenderSlotChain(host, entry);
        if (Object.values(entry.children).some(s => s.scope !== "root")) {
            const adapter = host.scope("session");
            if (adapter !== undefined)
                props.SessionProvider = scopeAreaProvider(adapter);
        }
    }
    const injected = spec.scope === "root" ? cachedRootInject(entry, store?.actions) : spec.scope === "session" ? cachedSessionInject(entry, binding, store?.actions) : cachedSessionMaybeInject(entry, binding, store?.actions);
    const slot = cachedSlotInject(spec.inject);
    return { props: { ...props, ...injected, ...slot.props }, factories: slot.slotHookFactories, standard };
}
export function contextualBindings(slotKey, bindings, context, present) {
    if (!bindings.factories)
        return EMPTY_INJECTED_PROPS;
    if (!present)
        throw new SlotAssemblyError("slot '" + slotKey + "' has contextual injected Hooks but no hookContext");
    return bindSlotHookFactories(bindings.factories, bindings.standard, context);
}
