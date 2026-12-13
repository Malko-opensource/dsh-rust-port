// Generated from the pinned boot theme body and typography templates.
const GENERIC_FAMILIES = new Set(["serif","sans-serif","monospace","cursive","fantasy","system-ui","ui-serif","ui-sans-serif","ui-monospace","ui-rounded","emoji","math","fangsong","-apple-system","blinkmacsystemfont"]);
"use strict";
function normalizeFontFamily(value) {
    return value.split(',')
        .map(name => name.replace(/["'\\<>\u0000-\u001f\u007f]/gu, '').replace(/\s+/gu, ' ').trim())
        .filter(name => name !== '')
        .map(name => GENERIC_FAMILIES.has(name.toLowerCase()) ? name : `"${name}"`)
        .join(', ');
}
const body = ["(() => {\n  const preference = ","\n  const systemDark = preference === 'system'\n    && typeof matchMedia !== 'undefined'\n    && matchMedia('(prefers-color-scheme: dark)').matches\n  const dark = preference === 'dark' || systemDark\n  document.documentElement.dataset.dsThemeSource = preference\n  document.body.toggleAttribute('data-ds-dark-theme', dark)","\n})()"];
const setter = ["\n  document.body.style.setProperty(",", ",")"];
const roles = [["fontSize","--dsh-content-font-size",10,22,14,"textFontFamily","--dsh-font-family-text"],["codeFontSize","--dsh-code-font-size",10,16,11,"codeFontFamily","--dsh-font-family-code"],["terminalFontSize","--dsh-terminal-font-size",10,20,13,"terminalFontFamily","--dsh-font-family-terminal"]];
// Validate the entire source template before applying its literal data to this document.
export function applyPackagedBootTheme(row, page = window) {
  if (row?.kind !== 'script' || row.placement !== 'body' || typeof row.text !== 'string' || !row.text.startsWith(body[0])) return false;
  const end = row.text.indexOf(body[1], body[0].length);
  if (end < 0 || !row.text.endsWith(body[2])) return false;
  let preference;
  try { preference = JSON.parse(row.text.slice(body[0].length, end)); } catch { return false; }
  if (!['light', 'dark', 'system'].includes(preference)) return false;
  const text = row.text.slice(end + body[1].length, -body[2].length);
  const pairs = [];
  for (const line of text.split('\n').slice(1)) {
    if (!('\n' + line).startsWith(setter[0]) || !line.endsWith(setter[2])) return false;
    try {
      const pair = JSON.parse('[' + ('\n' + line).slice(setter[0].length, -setter[2].length) + ']');
      if (pair.length !== 2 || !pair.every(v => typeof v === 'string')) return false;
      pairs.push(pair);
    } catch { return false; }
  }
  let at = 0;
  for (const [, key, min, max] of roles) {
    const pair = pairs[at++];
    if (!pair || pair[0] !== key || !/^[0-9]+px$/.test(pair[1])) return false;
    const px = Number(pair[1].slice(0, -2));
    if (px < min || px > max || pair[1] !== px + 'px') return false;
  }
  for (const role of roles) {
    if (pairs[at]?.[0] === role[6]) {
      const value = pairs[at++][1];
      if (!value || normalizeFontFamily(value) !== value) return false;
    }
  }
  if (at !== pairs.length) return false;
  const canonical = body[0] + JSON.stringify(preference) + body[1] + pairs.map(([key,val]) =>
    setter[0] + JSON.stringify(key) + setter[1] + JSON.stringify(val) + setter[2]).join('') + body[2];
  if (canonical !== row.text) return false;
  const dark = preference === 'dark' || (preference === 'system' && page.matchMedia?.('(prefers-color-scheme: dark)').matches === true);
  page.document.documentElement.dataset.dsThemeSource = preference;
  page.document.body.toggleAttribute('data-ds-dark-theme', dark);
  for (const [key, val] of pairs) page.document.body.style.setProperty(key, val);
  return true;
}
