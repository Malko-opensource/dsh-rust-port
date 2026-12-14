// Generated from the index injection listeners, boot templates, and release selection.
pub(super) const QUEUE: &str = "(()=>{\nconst pendingQueue=[]\nwindow.__ModuleLoader__={\n  mode:\"queue\",\n  pendingQueue,\n  load(registration){pendingQueue.push(registration)},\n  create(options){\n    if(this.mode!==\"queue\")throw new Error(\"client-modules: window.__ModuleLoader__.create called after module-system boot\")\n    const index=pendingQueue.findIndex(registration=>registration.id===\"@deepseek-ai/dsh-client-modules\")\n    const registration=pendingQueue[index]\n    if(registration===undefined)throw new Error(\"client-modules: HTML did not preload @deepseek-ai/dsh-client-modules/client.js\")\n    pendingQueue.splice(index,1)\n    const exports=registration.factory(specifier=>{\n      throw new Error('client-modules: @deepseek-ai/dsh-client-modules/client.js requested external \"'+specifier+'\" before the module system existed')\n    })\n    if(typeof exports!==\"object\"||exports===null||typeof exports.createClientModuleSystem!==\"function\"||typeof exports.apply!==\"function\"){\n      throw new Error(\"client-modules: @deepseek-ai/dsh-client-modules/client.js did not export the bootstrap module face\")\n    }\n    return exports.createClientModuleSystem(this,{id:registration.id,exports},options)\n  }\n}\n})()";
pub(super) const VERSION: &str = "0.2.3-alpha.3";
pub(super) const COMMIT: &str = "841f76d3c51966375ebed9b25512ebce4ac02079";
pub(super) const REMOTE_GLOBAL: &str = "__DSH_REMOTE_ACCESS__";
pub(super) const BASELINE: &str = "baseline";
pub(super) const CONTACT_GLOBAL: &str = "__DSH_CONTACT_CONFIG__";
pub(super) const LIGHT_CSS: &str = ":root{color-scheme:light}body{background-color:#fff;--dsh-boot-bg:#fff}";
pub(super) const DARK_CSS: &str = ":root{color-scheme:dark}body{background-color:#151517;--dsh-boot-bg:#151517}";
pub(super) const SYSTEM_CSS: &str = ":root{color-scheme:light}body{background-color:#fff;--dsh-boot-bg:#fff}@media(prefers-color-scheme:dark){:root{color-scheme:dark}body{background-color:#151517;--dsh-boot-bg:#151517}}";
pub(super) const BODY: [&str; 3] = ["(() => {\n  const preference = ", "\n  const systemDark = preference === 'system'\n    && typeof matchMedia !== 'undefined'\n    && matchMedia('(prefers-color-scheme: dark)').matches\n  const dark = preference === 'dark' || systemDark\n  document.documentElement.dataset.dsThemeSource = preference\n  document.body.toggleAttribute('data-ds-dark-theme', dark)", "\n})()"];
pub(super) const SETTER: [&str; 3] = ["\n  document.body.style.setProperty(", ", ", ")"];
pub(super) const GENERIC: &[&str] = &["serif", "sans-serif", "monospace", "cursive", "fantasy", "system-ui", "ui-serif", "ui-sans-serif", "ui-monospace", "ui-rounded", "emoji", "math", "fangsong", "-apple-system", "blinkmacsystemfont"];
pub(super) const ROLES: &[(&str, &str, u64, u64, u64, &str, &str)] = &[
    ("fontSize", "--dsh-content-font-size", 10, 22, 14, "textFontFamily", "--dsh-font-family-text"),
    ("codeFontSize", "--dsh-code-font-size", 10, 16, 11, "codeFontFamily", "--dsh-font-family-code"),
    ("terminalFontSize", "--dsh-terminal-font-size", 10, 20, 13, "terminalFontFamily", "--dsh-font-family-terminal"),
];
