import { SlotAssemblyError } from './ported/packages/client/ui-renderer/src/client/errors.ts';
import { StaleAuthorizationError, SlotOwnershipError } from './client-modules/packages/client/ui-slots/src/client/index.js';
import { factoryChildKit, boundRenderFactorySlot } from './slot-dispatch.js';
import { standardProps, assertNoPropOverlap } from './slot-bindings.js';
let nextSessionGenerationKey = 0;
const sessionGenerationKeys = new WeakMap();
function sessionGenerationKeyOf(binding) {
    let key = sessionGenerationKeys.get(binding.ctx);
    if (key === undefined) {
        key = nextSessionGenerationKey++;
        sessionGenerationKeys.set(binding.ctx, key);
    }
    return key;
}
const FIRST_INCARNATION = { adopted: undefined, epoch: 0 };
export const EMPTY_FACTORY_SELECTION = {};
export function trackIncarnation() {
    let state = FIRST_INCARNATION;
    const setState = next => { state = next; };
    return binding => {
        const identity = binding.key === undefined
            ? undefined
            : binding.ctx;
        let { adopted, epoch } = state;
        if (identity !== undefined && adopted === undefined) {
            adopted = identity;
            setState({ adopted, epoch });
        }
        else if (adopted !== undefined && identity !== undefined && identity !== adopted) {
            adopted = identity;
            epoch += 1;
            setState({ adopted, epoch });
        }
        else if (adopted !== undefined && identity === undefined) {
            adopted = undefined;
            epoch += 1;
            setState({ adopted, epoch });
        }
        return epoch;
    };
}
export function factoryPlan(host, name, ancestors, selected, binding, maybeEpoch, version) {
    const definition = host.factoryOf(name);
    if (definition === undefined)
        return;
    if (ancestors.has(name))
        throw new SlotOwnershipError(`recursive render of factory '${name}'`);
    for (const localName of Object.keys(selected)) {
        if (definition.slots?.[localName] === undefined) {
            throw new SlotOwnershipError(`local slot '${localName}' is not declared by factory '${name}'`);
        }
    }
    const scopeIdentity = definition.scope === 'root'
        ? 'root'
        : definition.scope === 'session'
            ? binding.key === undefined
                ? 'session:absent'
                : `session:${sessionGenerationKeyOf(binding)}`
            : `session-maybe:${maybeEpoch}`;
    const Anchor = definition.inline ? 'span' : 'div';
    return { definition, Anchor, key: [name, version, scopeIdentity].join(":") };
}
export function occurrenceBinding(definition, binding) {
    if (definition.scope === "root")
        return undefined;
    if (definition.scope === "session") {
        if (binding.key === undefined) {
            throw new SlotAssemblyError(`strict session factory '${definition.name}' rendered without a scope binding`);
        }
    }
    return binding;
}
export function factoryProps(definition, kit, injected, inputProps, useFactorySlotRuntime) {
    assertNoPropOverlap(`factory '${definition.name}' inject`, kit, injected);
    const provided = { ...kit, ...injected, useFactorySlot: useFactorySlotRuntime };
    assertNoPropOverlap(`factory '${definition.name}' occurrence`, provided, inputProps);
    return { ...provided, ...inputProps };
}
export function chooseFactoryLocal(occurrence, name, fallback) {
    if (occurrence === null)
        throw new SlotAssemblyError('useFactorySlot() called outside a Factory occurrence');
    if (!occurrence.host.isFactoryLive(occurrence.definition)) {
        throw new StaleAuthorizationError(`useFactorySlot('${name}') from a disposed Factory`);
    }
    const declared = occurrence.definition.slots?.[name];
    if (declared === undefined) {
        throw new SlotOwnershipError(`local slot '${name}' is not declared by factory '${occurrence.definition.name}'`);
    }
    const selected = occurrence.selected[name];
    const Selected = selected ?? fallback;
    const usesFallback = selected === undefined;
    const { definition, host } = occurrence;
    const Anchor = declared.inline ? 'span' : 'div';
    const localSlotKey = `${definition.name}:${name}`;
    return { localSlotKey, Anchor, host, definition, name, usesFallback, Selected, declared };
}
export function localFactoryProps(choice, current, localScopeBinding, localMaybeEpoch, localProps) {
    const { host, definition, name, declared, usesFallback } = choice;
    if (!host.isFactoryLive(definition)) {
        throw new StaleAuthorizationError(`local slot '${name}' from a disposed Factory`);
    }
    if (current === null || current.definition !== definition) {
        throw new SlotOwnershipError(`local slot '${name}' rendered outside factory '${definition.name}'`);
    }
    if (declared.scope === 'session' && localScopeBinding.key === undefined) {
        throw new SlotAssemblyError(`strict session local slot '${name}' from factory '${definition.name}' rendered without a scope binding`);
    }
    const localOwner = usesFallback ? definition : current.caller;
    const localScopeIdentity = declared.scope === 'root'
        ? 'root'
        : declared.scope === 'session'
            ? `session:${sessionGenerationKeyOf(localScopeBinding)}`
            : `session-maybe:${localMaybeEpoch}`;
    const localStandard = standardProps(declared.scope, current.rootBinding, localScopeBinding);
    const localRegistrationKit = {
        ...current.registrationKit,
        ...factoryChildKit(host, definition, localOwner),
        renderFactorySlot: boundRenderFactorySlot(localOwner),
    };
    assertNoPropOverlap(`factory '${definition.name}' local slot '${name}'`, localRegistrationKit, localStandard);
    const provided = { ...localRegistrationKit, ...localStandard };
    assertNoPropOverlap(`factory '${definition.name}' local slot '${name}'`, provided, localProps);
    return { localOwner, localScopeIdentity, props: { ...provided, ...localProps } };
}
export function reportFactoryFailure(name, onEntryError, error) {
    if (error instanceof SlotAssemblyError)
        throw error;
    (function (error) {
        console.error(`slot factory occurrence crashed in '${this.props.name}':`, error);
        this.props.onEntryError(error);
    }).call({ props: { name, onEntryError } }, error);
}
