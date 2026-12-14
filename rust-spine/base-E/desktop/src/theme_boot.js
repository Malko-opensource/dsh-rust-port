(function(config){
"use strict";
const FONT_SIZE_FIELD = 'fontSize';
const FONT_SIZE_MIN = 10;
const FONT_SIZE_MAX = 22;
const DEFAULT_FONT_SIZE = 14;
const FONT_ROLES = ['text', 'code', 'terminal'];
const FONT_SIZE_SPECS = {
    text: { field: FONT_SIZE_FIELD, variable: '--dsh-content-font-size', min: FONT_SIZE_MIN, max: FONT_SIZE_MAX, default: DEFAULT_FONT_SIZE },
    code: { field: 'codeFontSize', variable: '--dsh-code-font-size', min: 10, max: 16, default: 11 },
    terminal: { field: 'terminalFontSize', variable: '--dsh-terminal-font-size', min: 10, max: 20, default: 13 },
};
const FONT_FAMILY_FIELDS = {
    text: 'textFontFamily',
    code: 'codeFontFamily',
    terminal: 'terminalFontFamily',
};
function fontFamilyVariable(kind) {
    return `--dsh-font-family-${kind}`;
}
const GENERIC_FAMILIES = new Set([
    'serif', 'sans-serif', 'monospace', 'cursive', 'fantasy', 'system-ui', 'ui-serif', 'ui-sans-serif',
    'ui-monospace', 'ui-rounded', 'emoji', 'math', 'fangsong', '-apple-system', 'blinkmacsystemfont',
]);
function normalizeFontFamily(value) {
    return value.split(',')
        .map(name => name.replace(/["'\\<>\u0000-\u001f\u007f]/gu, '').replace(/\s+/gu, ' ').trim())
        .filter(name => name !== '')
        .map(name => GENERIC_FAMILIES.has(name.toLowerCase()) ? name : `"${name}"`)
        .join(', ');
}
const LIGHT_BACKGROUND = '#fff';
const DARK_BACKGROUND = '#151517';
function bootThemeStyle(preference) {
    const light = `:root{color-scheme:light}body{background-color:${LIGHT_BACKGROUND};--dsh-boot-bg:${LIGHT_BACKGROUND}}`;
    const dark = `:root{color-scheme:dark}body{background-color:${DARK_BACKGROUND};--dsh-boot-bg:${DARK_BACKGROUND}}`;
    if (preference === 'light')
        return light;
    if (preference === 'dark')
        return dark;
    return `${light}@media(prefers-color-scheme:dark){${dark}}`;
}
function start(config) {
    const stored = config.preference;
    const fontSizes = {}, fontFamilies = {};
    for (const role of FONT_ROLES) {
        fontSizes[role] = config[FONT_SIZE_SPECS[role].field];
        fontFamilies[role] = config[FONT_FAMILY_FIELDS[role]];
    }
    let styled = false;
    function install() {
        if (document.head && !styled) {
            const style = document.createElement("style");
            style.textContent = bootThemeStyle(stored);
            document.head.prepend(style);
            styled = true;
        }
        if (!styled || !document.body)
            return false;
        (() => {
            const preference = stored;
            const systemDark = preference === 'system'
                && typeof matchMedia !== 'undefined'
                && matchMedia('(prefers-color-scheme: dark)').matches;
            const dark = preference === 'dark' || systemDark;
            document.documentElement.dataset.dsThemeSource = preference;
            document.body.toggleAttribute('data-ds-dark-theme', dark);
            for (const role of FONT_ROLES) {
                document.body.style.setProperty((FONT_SIZE_SPECS[role].variable), (`${fontSizes[role]}px`));
            }
            for (const kind of FONT_ROLES) {
                const list = normalizeFontFamily(fontFamilies[kind]);
                if (!(list === '')) {
                    document.body.style.setProperty((fontFamilyVariable(kind)), (list));
                }
            }
        })();
        const media = typeof matchMedia === "function" && matchMedia("(prefers-color-scheme: dark)");
        if (media) {
            const follow = () => { if (document.documentElement.dataset.dsThemeSource === "system")
                document.body.toggleAttribute("data-ds-dark-theme", media.matches); };
            media.addEventListener("change", follow);
            window.addEventListener("pagehide", () => media.removeEventListener("change", follow), { once: true });
        }
        return true;
    }
    if (!install()) {
        const obs = new MutationObserver(() => { if (install())
            obs.disconnect(); });
        obs.observe(document, { childList: true, subtree: true });
    }
}

start(config);
})