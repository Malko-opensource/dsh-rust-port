export function bindInspectorKeyboard(frame, readBinding) {
    let release;
    const attach = () => {
        release?.();
        release = undefined;
        const document = frame.contentDocument;
        if (document === null)
            return;
        const keydown = (event) => {
            if (event.defaultPrevented || event.isComposing || event.getModifierState('AltGraph'))
                return;
            const binding = readBinding();
            if (binding == null || binding.secondCode !== undefined || binding.code !== event.code)
                return;
            const flags = [event.ctrlKey, event.altKey, event.shiftKey, event.metaKey];
            if (!['control', 'alt', 'shift', 'meta'].every((modifier, index) => binding.modifiers.includes(modifier) === flags[index]))
                return;
            const forwarded = new KeyboardEvent('keydown', {
                key: event.key, code: event.code, ctrlKey: event.ctrlKey, altKey: event.altKey,
                shiftKey: event.shiftKey, metaKey: event.metaKey, repeat: event.repeat,
                bubbles: true, cancelable: true, composed: true,
            });
            if (!frame.dispatchEvent(forwarded))
                event.preventDefault();
        };
        document.addEventListener('keydown', keydown);
        release = () => { document.removeEventListener('keydown', keydown); };
    };
    frame.addEventListener('load', attach);
    attach();
    return () => { frame.removeEventListener('load', attach); release?.(); };
}
