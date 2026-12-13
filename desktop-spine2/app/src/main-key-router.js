import { bindingKey } from './ported/packages/client/shortcuts/src/binding.js';
export function createMainKeyRouter() {
    let deadKey = false;
    const held = new Set();
    const consumed = new Map();
    let inputFrame = null;
    let inputRevision;
    function reset() { deadKey = false; held.clear(); consumed.clear(); inputFrame = null; inputRevision = undefined; }
    function route(event, input, frame, revision, recording, keys, scopedDesktop) {
        if (event.defaultPrevented || revision === undefined || frame === null) {
            reset();
            return;
        }
        const modifiers = ['control', 'alt', 'shift', 'meta'].filter(modifier => input[modifier]);
        const key = bindingKey({ code: input.code, modifiers });
        const match = keys.has(key);
        const composing = input.isComposing || input.key === 'Dead' || deadKey || input.modifiers.includes('altgr');
        if (input.type === 'keyDown')
            deadKey = input.key === 'Dead';
        if (recording || composing || frame === null) {
            held.clear();
            consumed.clear();
            return;
        }
        let binding = { code: input.code, modifiers };
        let priority = false;
        if (scopedDesktop) {
            if (frame !== inputFrame || inputRevision !== revision) {
                held.clear();
                inputFrame = frame;
                inputRevision = revision;
            }
            const modifierKey = /^(Control|Alt|Shift|Meta)(Left|Right)$/u.test(input.code);
            if (input.type === 'keyUp') {
                // A chord's first key reached the renderer, so its release must reach the same input handlers.
                if (consumed.get(input.code) === 'press')
                    event.preventDefault();
                consumed.delete(input.code);
                held.delete(input.code);
                if (modifierKey)
                    held.clear();
                return;
            }
            if (!input.isAutoRepeat)
                consumed.delete(input.code);
            if (modifierKey) {
                held.clear();
                return;
            }
            if (input.isAutoRepeat && consumed.has(input.code) && !match) {
                event.preventDefault();
                return;
            }
            if (input.isAutoRepeat && !held.has(input.code) && !match)
                return;
            held.add(input.code);
            const codes = [input.code, ...[...held].filter(value => value !== input.code)];
            codes.sort();
            const pair = { code: codes[0], ...(codes[1] === undefined ? {} : { secondCode: codes[1] }), modifiers };
            priority = keys.has(key);
            if (codes.length === 2 && keys.has(bindingKey(pair))) {
                binding = pair;
                priority = true;
            }
        }
        const main = true;
        if (!priority && (main || !match))
            return;
        event.preventDefault();
        if (input.type !== 'keyDown')
            return;
        if (scopedDesktop) {
            if (!input.isAutoRepeat) {
                if (binding.secondCode !== undefined) {
                    consumed.set(binding.code, 'repeat');
                    consumed.set(binding.secondCode, 'repeat');
                }
                consumed.set(input.code, 'press');
            }
            // Electron can omit both keyups after interception; completed presses cannot seed another chord.
            held.clear();
        }
        return { kind: 'keyboard', frameName: '', revision, code: binding.code, ...(binding.secondCode === undefined ? {} : { secondCode: binding.secondCode }), repeat: input.isAutoRepeat, control: input.control, alt: input.alt, shift: input.shift, meta: input.meta };
    }
    return { route, reset };
}
