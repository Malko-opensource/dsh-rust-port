// Serializes an SVG element tree built with markdown/elements.svelte.js `element()` (string tags and function
// components, as the generated LinkIcon/SiteGlyph artwork returns) to markup for `{@html}`. The HTML parser puts
// <svg> content in the SVG namespace, so the DOM matches React's: no `xmlns` attribute on descendants, which
// markdown/Nodes.svelte adds through `<svelte:element xmlns>`.
import { Fragment, attributes, svgNamespace } from '../markdown/elements.svelte.js';

const escape = value => String(value).replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);

/**
 * @param {unknown} node - element tree, string, number, array, or null/boolean (renders nothing).
 * @returns {string} markup.
 */
export function svgMarkup(node) {
  if (node == null || typeof node === 'boolean') return '';
  if (typeof node === 'string' || typeof node === 'number') return escape(node);
  if (Array.isArray(node)) return node.map(svgMarkup).join('');
  const { type, props = {} } = node;
  if (type === Fragment) return svgMarkup(props.children);
  if (typeof type === 'function') return svgMarkup(type(props));
  const { children, ...rest } = props;
  const attrs = attributes(rest, svgNamespace);
  let out = '<' + type;
  for (const [name, value] of Object.entries(attrs)) {
    if (value == null || value === false || typeof value === 'function') continue;
    out += ' ' + name + '="' + escape(value) + '"';
  }
  return out + '>' + svgMarkup(children) + '</' + type + '>';
}
