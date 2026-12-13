const THEME_SOURCE_ATTRIBUTE = 'data-ds-theme-source';
export function syncNativeTheme(publish) {
    let observer;
    let sent;
    const send = () => {
        const value = document.documentElement.getAttribute(THEME_SOURCE_ATTRIBUTE);
        if (value === null || value === sent)
            return;
        sent = value;
        publish(value);
    };
    const observe = () => {
        (observer = new MutationObserver(send)).observe(document.documentElement, { attributeFilter: [THEME_SOURCE_ATTRIBUTE] });
        send();
    };
    // The preload runs before the document root exists; the theme bootstrap
    // script writes the attribute before DOMContentLoaded.
    if (document.readyState === 'loading')
        window.addEventListener('DOMContentLoaded', observe, { once: true });
    else
        observe();
    return () => { window.removeEventListener('DOMContentLoaded', observe); observer?.disconnect(); };
}
