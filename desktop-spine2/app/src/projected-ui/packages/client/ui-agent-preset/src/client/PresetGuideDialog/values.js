export function trapPresetReaderTab(event) {
    if (event.key !== 'Tab')
        return;
    const targets = Array.from(event.currentTarget.querySelectorAll('button:not([disabled]):not([tabindex="-1"]), [tabindex="0"]')).filter(element => !element.closest('[hidden]'));
    const first = targets[0];
    const last = targets[targets.length - 1];
    if (event.shiftKey && document.activeElement === first) {
        event.preventDefault();
        last?.focus();
    }
    else if (!event.shiftKey && document.activeElement === last) {
        event.preventDefault();
        first?.focus();
    }
}
