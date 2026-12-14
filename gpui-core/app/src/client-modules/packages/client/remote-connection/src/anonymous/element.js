export function definePairingElement(mount, locales, labels, css, recovery) {
    const styles = Object.fromEntries(['pairing', 'panel', 'title', 'hint', 'message', 'countdown', 'code', 'feedback', 'button', 'primary']
        .map(name => [name, `dsh-device-pairing-${name}`]));
    return ((Element) => {
        customElements.define('dsh-device-pairing', Element);
        return Element;
    })(class extends HTMLElement {
        dispose;
        connectedCallback() {
            if (this.dispose !== undefined)
                return;
            const view = this.ownerDocument.defaultView;
            if (view === null)
                return;
            const language = view.navigator.language.toLowerCase();
            const t = language.startsWith('zh') ? locales.zh : locales.en;
            const label = labels[language.replace(/-.*/, '')] ?? labels.en;
            this.dispose = mount(this, styles, t, label, {
                request: view.fetch.bind(view), navigate(url) { view.location.href = url; },
            }, recovery);
            const style = this.ownerDocument.createElement('style');
            style.textContent = css;
            this.prepend(style);
        }
        disconnectedCallback() {
            this.dispose?.();
            this.dispose = undefined;
            this.replaceChildren();
        }
    });
}
