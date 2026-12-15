import postcss from 'postcss';
import parseValue from 'postcss-value-parser';
import { posix } from 'node:path';

export const isStyleAsset = p => /\.(?:woff2?|ttf|otf|png|jpeg|jpg|webp|gif|svg|ico)$/.test(p);
export function styleDependencies(path, source, available) {
  const dependencies = new Set();
  let valid = true;
  function reference(url) {
    if (url.startsWith('#') || url.startsWith('data:')) return;
    if (/^[a-z]+:|^[\\/]|\\|%/i.test(url)) { valid = false; return; }
    const target = posix.join(posix.dirname(path), url.split(/[?#]/)[0]);
    if (!available.has(target) || !(isStyleAsset(target) || target.endsWith('.css'))) valid = false;
    else dependencies.add(target);
  }
  const css = postcss.parse(source, {from:path});
  css.walkAtRules(rule => {
    // Imports and ICSS may use aliases or a loader-specific resolution step.
    if (/^(import|value|use|forward)$/i.test(rule.name)) valid = false;
  });
  css.walkRules(rule => { if (rule.selector.includes(':import(')) valid = false; });
  css.walkDecls(decl => {
    if (decl.prop === 'composes' && /\bfrom\b/.test(decl.value)) valid = false;
    parseValue(decl.value).walk(node => {
      if (node.type === 'function' && /^(?:image-set|-webkit-image-set|src)$/i.test(node.value)) valid = false;
      if (node.type !== 'function' || node.value.toLowerCase() !== 'url') return;
      const parts = node.nodes.filter(n => n.type !== 'space' && n.type !== 'comment');
      if (parts.length !== 1 || !['word','string'].includes(parts[0].type)) valid = false;
      else reference(parts[0].value);
      return false;
    });
  });
  return valid ? [...dependencies] : null;
}
