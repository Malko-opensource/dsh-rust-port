import { SlotAssemblyError } from './ported/packages/client/ui-renderer/src/client/errors.ts';
import { StaleAuthorizationError, SlotOwnershipError } from './client-modules/packages/client/ui-slots/src/client/index.js';
import { element, fragment, SlotOutlet, FactoryOutlet } from './slot-elements.js';
const factoryRenderCache = new WeakMap();
const factoryChildKits = new WeakMap();
const renderSlotCache = new WeakMap();
const renderSlotChainCache = new WeakMap();
let nextEntryKey = 0;
const entryKeys = new WeakMap();
function entryKeyOf(entry) {
    let key = entryKeys.get(entry);
    if (key === undefined) {
        key = nextEntryKey++;
        entryKeys.set(entry, key);
    }
    return key;
}
const ANCHOR_STYLE = { display: 'contents' };
function renderChainResult(slotKey, elected, opts, Anchor, moduleName) {
    if (!opts?.overlay)
        return elected ?? element(fragment, null, opts?.fallback ?? null);
    return (element(fragment, null,
        element(Anchor, { "data-plugin": moduleName, "data-chain-overlay-fallback": slotKey, style: { display: elected === null ? 'contents' : 'none' } }, opts.fallback ?? null),
        elected));
}
function hocLayersFor(winners, entryKey) {
    const exactIds = new Set();
    if (entryKey !== undefined) {
        for (const entry of winners)
            if (entry.options.key === entryKey)
                exactIds.add(entry.options.id);
    }
    return winners
        .filter(entry => entry.options.key === undefined ? !exactIds.has(entry.options.id) : entry.options.key === entryKey)
        .sort((a, b) => (a.options.order ?? 0) - (b.options.order ?? 0));
}
const hocChains = new WeakMap();
function sameLayers(a, b) {
    return a.length === b.length && a.every((entry, index) => entry === b[index]);
}
function hocChainFor(host, slotKey, spec, entryKey) {
    let bySpec = hocChains.get(host);
    if (bySpec === undefined) {
        bySpec = new WeakMap();
        hocChains.set(host, bySpec);
    }
    let bySlot = bySpec.get(spec);
    if (bySlot === undefined) {
        bySlot = new Map();
        bySpec.set(spec, bySlot);
    }
    let chains = bySlot.get(slotKey);
    if (chains === undefined) {
        chains = new Map();
        bySlot.set(slotKey, chains);
    }
    const version = host.getVersion(slotKey);
    const cached = chains.get(entryKey);
    if (cached !== undefined && cached.version === version)
        return cached;
    const layers = hocLayersFor(host.entriesOfSlot(slotKey), entryKey);
    if (cached !== undefined && sameLayers(cached.layers, layers)) {
        cached.version = version;
        return cached;
    }
    const chain = { version, layers, render: layers.length === 0 ? renderHocContent : composeHocLayers(host, slotKey, spec, layers) };
    chains.set(entryKey, chain);
    return chain;
}
function composeHocLayers(host, slotKey, spec, layers) {
    const Anchor = spec.inline ? 'span' : 'div';
    return layers.reduceRight((renderInner, entry, index) => {
        const Layer = hocLayer(host, slotKey, spec, entry, renderInner);
        return (owner, children) => {
            const body = element(Layer, { owner: owner }, children);
            return index === 0 ? body : element(Anchor, { "data-plugin": entry.module ?? '', "data-slot-children": slotKey, style: ANCHOR_STYLE }, body);
        };
    }, renderHocContent);
}
const renderHocContent = (_owner, children) => children;
function HocOutlet({ ownerProps, renderLayers, children }) {
    if (renderLayers === renderHocContent)
        return children;
    return element(HocOutletBoundary, null, renderLayers(ownerProps, children));
}
export function boundRenderFactorySlot(caller) {
    let render = factoryRenderCache.get(caller);
    if (render !== undefined)
        return render;
    render = ((name, props, options) => (element(FactoryOutlet, { name: name, inputProps: props, slots: options?.slots, fallback: options?.fallback, caller: caller })));
    factoryRenderCache.set(caller, render);
    return render;
}
export function factoryChildKit(host, definition, supplier) {
    const children = definition.children;
    if (children === undefined)
        return undefined;
    let cached = factoryChildKits.get(definition);
    if (cached === undefined) {
        cached = { chain: Object.values(children).some(spec => spec.kind === 'chain'), bySupplier: new WeakMap() };
        factoryChildKits.set(definition, cached);
    }
    let kit = cached.bySupplier.get(supplier);
    if (kit !== undefined)
        return kit;
    const moduleName = supplier.module ?? '';
    kit = {
        renderSlot: (key, owner, opts) => {
            if (!host.isFactoryLive(definition)) {
                throw new StaleAuthorizationError(`renderSlot('${key}') from a disposed Factory`);
            }
            const declared = children[key];
            if (declared === undefined)
                throw new SlotOwnershipError(`slot '${key}' is not declared by this Factory`);
            if (declared.kind === 'chain')
                throw new SlotOwnershipError(`slot '${key}' is declared 'chain' — use renderSlotChain`);
            return element(SlotOutlet, { slotKey: key, ownerProps: owner, opts: opts, declaredInline: declared.inline === true, moduleName: moduleName });
        },
    };
    if (cached.chain) {
        kit.renderSlotChain = (key, owner, opts) => {
            if (!host.isFactoryLive(definition)) {
                throw new StaleAuthorizationError(`renderSlotChain('${key}') from a disposed Factory`);
            }
            const declared = children[key];
            if (declared === undefined)
                throw new SlotOwnershipError(`slot '${key}' is not declared by this Factory`);
            if (declared.kind !== 'chain') {
                throw new SlotOwnershipError(`slot '${key}' is declared '${declared.kind}', not 'chain' — use renderSlot`);
            }
            return element(SlotOutlet, { slotKey: key, ownerProps: owner, opts: opts, declaredInline: declared.inline === true, moduleName: moduleName });
        };
    }
    cached.bySupplier.set(supplier, kit);
    return kit;
}
export function boundRenderSlot(host, entry) {
    let binding = renderSlotCache.get(entry);
    if (!binding) {
        binding = (key, owner, opts) => {
            if (!host.isLive(entry)) {
                throw new StaleAuthorizationError(`renderSlot('${key}') from a disposed registration`);
            }
            const declared = entry.children?.[key];
            if (declared === undefined) {
                throw new SlotOwnershipError(`slot '${key}' is not declared by this entry's children`);
            }
            if (declared.kind === 'chain') {
                throw new SlotOwnershipError(`slot '${key}' is declared 'chain' — use renderSlotChain`);
            }
            return element(SlotOutlet, { slotKey: key, ownerProps: owner, opts: opts, declaredInline: declared.inline === true, moduleName: entry.module ?? '' });
        };
        renderSlotCache.set(entry, binding);
    }
    return binding;
}
export function boundRenderSlotChain(host, entry) {
    let binding = renderSlotChainCache.get(entry);
    if (!binding) {
        binding = (key, owner, opts) => {
            if (!host.isLive(entry)) {
                throw new StaleAuthorizationError(`renderSlotChain('${key}') from a disposed registration`);
            }
            const declared = entry.children?.[key];
            if (declared === undefined) {
                throw new SlotOwnershipError(`slot '${key}' is not declared by this entry's children`);
            }
            if (declared.kind !== 'chain') {
                throw new SlotOwnershipError(`slot '${key}' is declared '${declared.kind}', not 'chain' — use renderSlot`);
            }
            return element(SlotOutlet, { slotKey: key, ownerProps: owner, opts: opts, declaredInline: declared.inline === true, moduleName: entry.module ?? '' });
        };
        renderSlotChainCache.set(entry, binding);
    }
    return binding;
}
export class HocContentError extends Error {
    original;
    constructor(original) {
        super('hoc slot content failed', { cause: original });
        this.original = original;
    }
}
function HocContentBoundary({ children }) {
    return { kind: "barrier", children, propagate: (error) => {
            throw error instanceof HocContentError ? error : new HocContentError(error);
        } };
}
function HocOutletBoundary({ children }) {
    return { kind: "barrier", children, propagate: (error) => {
            throw error instanceof HocContentError ? error.original : error;
        } };
}
function hocLayer(host, slotKey, spec, entry, renderInner) {
    const onEntryError = (error) => {
        host.reportEntryError(slotKey, entry, error, { abdicate: false });
    };
    const forwardChildren = (owner, children) => (element(HocContentBoundary, null, renderInner(owner, children)));
    return function Layer({ owner, children }) { return { kind: "layer", identity: Layer, entry, owner, onEntryError, inner: forwardChildren(owner, children) }; };
}
export function reportSlotError(slotKey, onEntryError, error) {
    if (error instanceof SlotAssemblyError || error instanceof HocContentError)
        throw error;
    (function (error) {
        console.error(`slot entry crashed in '${this.props.slotKey}':`, error);
        this.props.onEntryError(error);
    }).call({ props: { slotKey, onEntryError } }, error);
}
export function selectSlot(host, { slotKey, ownerProps, opts, declaredInline, moduleName }, scopeBinding) {
    const spec = host.specOf(slotKey);
    if (spec === undefined) {
        const Anchor = declaredInline ? 'span' : 'div';
        return element(Anchor, { "data-slot": slotKey, style: ANCHOR_STYLE });
    }
    const Anchor = spec.inline === true ? 'span' : 'div';
    const outlet = (content, rootModule) => (element(Anchor, { "data-plugin": rootModule, "data-slot": slotKey, style: ANCHOR_STYLE }, content));
    if (spec.kind === 'chain' && opts?.fallbackOnly === true) {
        return outlet(renderChainResult(slotKey, null, opts, Anchor, moduleName), moduleName);
    }
    if (spec.scope === 'session' && scopeBinding.key === undefined) {
        throw new SlotAssemblyError(`strict session slot '${slotKey}' rendered without a scope binding`);
    }
    if (spec.kind === 'hoc') {
        const { render, layers } = hocChainFor(host, slotKey, spec, opts?.entryKey);
        const outer = layers[0];
        const children = outer === undefined ? opts?.children
            : element(Anchor, { "data-plugin": moduleName, "data-slot-children": slotKey, style: ANCHOR_STYLE }, opts?.children);
        return outlet(element(HocOutlet, { ownerProps: ownerProps, renderLayers: render }, children), outer === undefined ? moduleName : outer.module ?? '');
    }
    const entries = host.entriesOf(slotKey);
    const guarded = (entry, key, owner = ownerProps) => {
        const hasHookContext = opts !== undefined && Object.hasOwn(opts, 'hookContext');
        const hookContext = opts?.hookContext;
        const onEntryError = (error) => {
            host.reportEntryError(slotKey, entry, error, { abdicate: spec.kind !== 'chain' });
        };
        return { kind: 'entry', entry, key, owner, hookContext, hasHookContext, onEntryError };
    };
    const deadCell = () => outlet(element(Anchor, { "data-plugin": "", "data-slot-error": slotKey }));
    if (spec.kind === 'single') {
        const entry = host.entriesOfSlot(slotKey)[0];
        if (!entry)
            return entries.length > 0 ? deadCell() : outlet(opts?.fallback, moduleName);
        return outlet(guarded(entry, entryKeyOf(entry)), entry.module ?? '');
    }
    if (spec.kind === 'keyed') {
        const entry = host.entriesOfSlot(slotKey).find(e => e.options.key === opts?.entryKey);
        if (!entry) {
            const occupied = entries.some(e => e.options.key === opts?.entryKey);
            return occupied ? deadCell() : outlet(opts?.fallback, moduleName);
        }
        return outlet(guarded(entry, entryKeyOf(entry)), entry.module ?? '');
    }
    if (spec.kind === 'chain') {
        let elected = null;
        let electedModule = moduleName;
        for (const entry of entries) {
            let matched;
            try {
                matched = entry.select(ownerProps);
            }
            catch (error) {
                console.error(`chain selector crashed in '${slotKey}' (${entry.registrant ?? 'unknown registrant'}), treating as declined:`, error);
                continue;
            }
            if (matched !== null) {
                electedModule = entry.module ?? '';
                elected = guarded(entry, entryKeyOf(entry), { ...ownerProps, matched });
                break;
            }
        }
        return outlet(renderChainResult(slotKey, elected, opts, Anchor, moduleName), electedModule);
    }
    const winners = host.entriesOfSlot(slotKey);
    const rows = winners.map(entry => ({
        entry,
        id: entry.options.id,
        order: entry.options.order ?? 0,
    }));
    const rowIds = new Set(rows.map(row => row.id));
    for (const entry of entries) {
        if (rowIds.has(entry.options.id))
            continue;
        rowIds.add(entry.options.id);
        rows.push({ entry: undefined, id: entry.options.id, order: entry.options.order ?? 0 });
    }
    let list = [...rows].sort((a, b) => a.order - b.order);
    if (opts?.only !== undefined)
        list = list.filter(item => item.id === opts.only);
    if (list.length === 0)
        return outlet(opts?.fallback, moduleName);
    return outlet(element(fragment, null, list.map((item, i) => item.entry !== undefined
        ? (element(Anchor, { "data-plugin": item.entry.module ?? '', "data-slot-item": "", style: ANCHOR_STYLE, key: `e${entryKeyOf(item.entry)}` }, guarded(item.entry)))
        : element(Anchor, { "data-plugin": "", "data-slot-error": slotKey, key: `x${item.id ?? i}` }))));
}
