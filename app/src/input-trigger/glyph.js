// Candidate glyphs. The pinned candidate contract (ui-input-trigger types.ts:61, InputTriggerCandidate.icon) takes a
// glyph token or "an icon component from the shared icon set", which in the original is a React component
// (`ComponentType<IconProps>`, rendered by MenuView.tsx:183); a command contribution's `icon` (ui-commands) carries the
// same form into the slash menu. The product's own glyphs are Svelte components.
//
// Which renderer a glyph needs is decided by an explicit marker, never by the function's shape (a React component may
// declare extra parameters, and a compiled static Svelte component can take one):
// - a string is a glyph token (ReferenceIcon);
// - a component tagged as a Svelte glyph renders through Svelte. Every component of the product icon set
//   (ported ui-primitives icons/index.ts, the port of the original's shared icon set) is tagged here; any other Svelte
//   component a product contribution passes must be tagged with `svelteGlyph()` where it is contributed;
// - anything else is a glyph in the original's form, a React component, as the pinned contract defines it.
//
// The product ships no React runtime, so an original-style glyph is rendered here: the component is called with the
// seat's props and the element tree it returns (host elements, fragments, memo/forwardRef and nested function
// components, text) is written as DOM with react-dom's rules (react-dom-client setProp, setValueForStyle,
// setValueForAttribute, sanitizeURL, host-context namespaces). A glyph that needs React itself (hooks, context, lazy)
// throws outside a React render: it is rejected loudly, reported through the page's error reporting (reportError) and
// the console, and the seat is marked `data-glyph-rejected`.
import * as productIcons from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';

const svelteGlyphs = new WeakSet(Object.entries(productIcons)
  .filter(([name, value]) => name.startsWith('Icon') && typeof value === 'function').map(([, value]) => value));

/**
 * Tag a Svelte component as a candidate glyph the menu renders through Svelte (identity is kept).
 * @param component - a Svelte component taking `size`.
 * @returns the same component.
 */
export function svelteGlyph(component) {
  svelteGlyphs.add(component);
  return component;
}

/**
 * The renderer one candidate icon needs.
 * @param icon - the candidate's `icon` (defined).
 * @returns 'token', 'svelte' (a tagged Svelte glyph) or 'element' (an original-style React component).
 */
export function glyphRenderer(icon) {
  if (typeof icon === 'string') return 'token';
  return svelteGlyphs.has(icon) ? 'svelte' : 'element';
}

const ELEMENT_TYPES = new Set([Symbol.for('react.transitional.element'), Symbol.for('react.element')]);
const FRAGMENT = Symbol.for('react.fragment');
const MEMO = Symbol.for('react.memo');
const FORWARD_REF = Symbol.for('react.forward_ref');
const SVG_NS = 'http://www.w3.org/2000/svg';
const MATH_NS = 'http://www.w3.org/1998/Math/MathML';
const HTML_NS = 'http://www.w3.org/1999/xhtml';
const XLINK_NS = 'http://www.w3.org/1999/xlink';
const XML_NS = 'http://www.w3.org/XML/1998/namespace';

// react-dom-client `aliases`.
const ALIASES = new Map([['acceptCharset', 'accept-charset'], ['htmlFor', 'for'], ['httpEquiv', 'http-equiv'],
  ['crossOrigin', 'crossorigin'], ['accentHeight', 'accent-height'], ['alignmentBaseline', 'alignment-baseline'],
  ['arabicForm', 'arabic-form'], ['baselineShift', 'baseline-shift'], ['capHeight', 'cap-height'], ['clipPath', 'clip-path'],
  ['clipRule', 'clip-rule'], ['colorInterpolation', 'color-interpolation'],
  ['colorInterpolationFilters', 'color-interpolation-filters'], ['colorProfile', 'color-profile'],
  ['colorRendering', 'color-rendering'], ['dominantBaseline', 'dominant-baseline'], ['enableBackground', 'enable-background'],
  ['fillOpacity', 'fill-opacity'], ['fillRule', 'fill-rule'], ['floodColor', 'flood-color'], ['floodOpacity', 'flood-opacity'],
  ['fontFamily', 'font-family'], ['fontSize', 'font-size'], ['fontSizeAdjust', 'font-size-adjust'], ['fontStretch', 'font-stretch'],
  ['fontStyle', 'font-style'], ['fontVariant', 'font-variant'], ['fontWeight', 'font-weight'], ['glyphName', 'glyph-name'],
  ['glyphOrientationHorizontal', 'glyph-orientation-horizontal'], ['glyphOrientationVertical', 'glyph-orientation-vertical'],
  ['horizAdvX', 'horiz-adv-x'], ['horizOriginX', 'horiz-origin-x'], ['imageRendering', 'image-rendering'],
  ['letterSpacing', 'letter-spacing'], ['lightingColor', 'lighting-color'], ['markerEnd', 'marker-end'], ['markerMid', 'marker-mid'],
  ['markerStart', 'marker-start'], ['maskType', 'mask-type'], ['overlinePosition', 'overline-position'],
  ['overlineThickness', 'overline-thickness'], ['paintOrder', 'paint-order'], ['panose-1', 'panose-1'],
  ['pointerEvents', 'pointer-events'], ['renderingIntent', 'rendering-intent'], ['shapeRendering', 'shape-rendering'],
  ['stopColor', 'stop-color'], ['stopOpacity', 'stop-opacity'], ['strikethroughPosition', 'strikethrough-position'],
  ['strikethroughThickness', 'strikethrough-thickness'], ['strokeDasharray', 'stroke-dasharray'],
  ['strokeDashoffset', 'stroke-dashoffset'], ['strokeLinecap', 'stroke-linecap'], ['strokeLinejoin', 'stroke-linejoin'],
  ['strokeMiterlimit', 'stroke-miterlimit'], ['strokeOpacity', 'stroke-opacity'], ['strokeWidth', 'stroke-width'],
  ['textAnchor', 'text-anchor'], ['textDecoration', 'text-decoration'], ['textRendering', 'text-rendering'],
  ['transformOrigin', 'transform-origin'], ['underlinePosition', 'underline-position'],
  ['underlineThickness', 'underline-thickness'], ['unicodeBidi', 'unicode-bidi'], ['unicodeRange', 'unicode-range'],
  ['unitsPerEm', 'units-per-em'], ['vAlphabetic', 'v-alphabetic'], ['vHanging', 'v-hanging'], ['vIdeographic', 'v-ideographic'],
  ['vMathematical', 'v-mathematical'], ['vectorEffect', 'vector-effect'], ['vertAdvY', 'vert-adv-y'],
  ['vertOriginX', 'vert-origin-x'], ['vertOriginY', 'vert-origin-y'], ['wordSpacing', 'word-spacing'],
  ['writingMode', 'writing-mode'], ['xmlnsXlink', 'xmlns:xlink'], ['xHeight', 'x-height']]);
// react-dom-client `unitlessNumbers`.
const UNITLESS = new Set(('animationIterationCount aspectRatio borderImageOutset borderImageSlice borderImageWidth boxFlex '
  + 'boxFlexGroup boxOrdinalGroup columnCount columns flex flexGrow flexPositive flexShrink flexNegative flexOrder gridArea '
  + 'gridRow gridRowEnd gridRowSpan gridRowStart gridColumn gridColumnEnd gridColumnSpan gridColumnStart fontWeight '
  + 'lineClamp lineHeight opacity order orphans scale tabSize widows zIndex zoom fillOpacity floodOpacity stopOpacity '
  + 'strokeDasharray strokeDashoffset strokeMiterlimit strokeOpacity strokeWidth MozAnimationIterationCount MozBoxFlex '
  + 'MozBoxFlexGroup MozLineClamp msAnimationIterationCount msFlex msZoom msFlexGrow msFlexNegative msFlexOrder '
  + 'msFlexPositive msFlexShrink msGridColumn msGridColumnSpan msGridRow msGridRowSpan WebkitAnimationIterationCount '
  + 'WebkitBoxFlex WebKitBoxFlexGroup WebkitBoxOrdinalGroup WebkitColumnCount WebkitColumns WebkitFlex WebkitFlexGrow '
  + 'WebkitFlexPositive WebkitFlexShrink WebkitLineClamp').split(' '));
const BOOLEANISH = new Set(['contentEditable', 'spellCheck', 'draggable', 'value', 'autoReverse', 'externalResourcesRequired',
  'focusable', 'preserveAlpha']);
const BOOLEAN = new Set(['inert', 'allowFullScreen', 'async', 'autoPlay', 'controls', 'credentialless', 'default', 'defer',
  'disabled', 'disablePictureInPicture', 'disableRemotePlayback', 'formNoValidate', 'hidden', 'loop', 'noModule',
  'noValidate', 'open', 'playsInline', 'readOnly', 'required', 'reversed', 'scoped', 'seamless', 'itemScope']);
const NAMESPACED = new Map([['xlinkActuate', [XLINK_NS, 'xlink:actuate']], ['xlinkArcrole', [XLINK_NS, 'xlink:arcrole']],
  ['xlinkRole', [XLINK_NS, 'xlink:role']], ['xlinkShow', [XLINK_NS, 'xlink:show']], ['xlinkTitle', [XLINK_NS, 'xlink:title']],
  ['xlinkType', [XLINK_NS, 'xlink:type']], ['xmlBase', [XML_NS, 'xml:base']], ['xmlLang', [XML_NS, 'xml:lang']],
  ['xmlSpace', [XML_NS, 'xml:space']]]);
const IGNORED = new Set(['children', 'suppressContentEditableWarning', 'suppressHydrationWarning', 'defaultValue',
  'defaultChecked', 'innerHTML', 'ref', 'key', 'autoFocus', 'innerText', 'textContent', 'dangerouslySetInnerHTML']);
const VALID_ATTRIBUTE_NAME = /^[:A-Z_a-zÀ-ÖØ-öø-˿Ͱ-ͽͿ-῿‌-‍⁰-↏Ⰰ-⿯、-퟿豈-﷏ﷰ-�][:A-Z_a-zÀ-ÖØ-öø-˿Ͱ-ͽͿ-῿‌-‍⁰-↏Ⰰ-⿯、-퟿豈-﷏ﷰ-�\-.0-9·̀-ͯ‿-⁀]*$/;
const JAVASCRIPT_PROTOCOL = /^[\u0000-\u001F ]*j[\r\n\t]*a[\r\n\t]*v[\r\n\t]*a[\r\n\t]*s[\r\n\t]*c[\r\n\t]*r[\r\n\t]*i[\r\n\t]*p[\r\n\t]*t[\r\n\t]*:/i;
const BLOCKED_URL = "javascript:throw new Error('React has blocked a javascript: URL as a security precaution.')";
const sanitizeURL = url => JAVASCRIPT_PROTOCOL.test('' + url) ? BLOCKED_URL : url;
const unusable = value => typeof value === 'function' || typeof value === 'symbol';

function setValueForStyle(style, name, value) {
  const custom = name.indexOf('--') === 0;
  if (value == null || typeof value === 'boolean' || value === '') {
    if (custom) style.setProperty(name, '');
    else if (name === 'float') style.cssFloat = '';
    else style[name] = '';
  } else if (custom) style.setProperty(name, value);
  else if (typeof value !== 'number' || value === 0 || UNITLESS.has(name)) {
    if (name === 'float') style.cssFloat = value;
    else style[name] = ('' + value).trim();
  } else style[name] = value + 'px';
}

function setValueForAttribute(element, name, value) {
  if (!VALID_ATTRIBUTE_NAME.test(name)) return;
  if (value === null || value === undefined || unusable(value)) return;
  if (typeof value === 'boolean') {
    const prefix = name.toLowerCase().slice(0, 5);
    if (prefix !== 'data-' && prefix !== 'aria-') return;
  }
  element.setAttribute(name, value);
}

function setKnown(element, name, value) {
  if (value === null || value === undefined || unusable(value) || typeof value === 'boolean') return;
  element.setAttribute(name, value);
}

/** react-dom-client setProp for a freshly created host element (no previous value). */
function setProp(element, tag, key, value) {
  if (IGNORED.has(key)) return;
  switch (key) {
    case 'className': setKnown(element, 'class', value); return;
    case 'tabIndex': setKnown(element, 'tabindex', value); return;
    case 'dir': case 'role': case 'viewBox': case 'width': case 'height': setKnown(element, key, value); return;
    case 'style':
      if (value != null && typeof value !== 'object') throw new Error('The `style` prop expects a mapping from style properties to values');
      if (value != null) for (const name in value) if (Object.hasOwn(value, name)) setValueForStyle(element.style, name, value[name]);
      return;
    case 'data':
      if (tag !== 'object') { setKnown(element, 'data', value); return; }
    // falls through
    case 'src': case 'href':
      if (value === '' && (tag !== 'a' || key !== 'href')) return;
      if (value == null || unusable(value) || typeof value === 'boolean') return;
      element.setAttribute(key, sanitizeURL(value));
      return;
    case 'action': case 'formAction':
      if (value == null || unusable(value) || typeof value === 'boolean') return;
      element.setAttribute(key, sanitizeURL(value));
      return;
    case 'xlinkHref':
      if (value == null || unusable(value) || typeof value === 'boolean') return;
      element.setAttributeNS(XLINK_NS, 'xlink:href', sanitizeURL(value));
      return;
    case 'multiple': case 'muted': element[key] = Boolean(value) && !unusable(value); return;
    case 'capture': case 'download':
      if (value === true) element.setAttribute(key, '');
      else if (value !== false && value != null && !unusable(value)) element.setAttribute(key, value);
      return;
    case 'cols': case 'rows': case 'size': case 'span':
      if (value != null && !unusable(value) && !isNaN(value) && value >= 1) element.setAttribute(key, value);
      return;
    case 'rowSpan': case 'start':
      if (value != null && !unusable(value) && !isNaN(value)) element.setAttribute(key, value);
      return;
    case 'is': case 'popover': setValueForAttribute(element, key, value); return;
  }
  if (BOOLEANISH.has(key)) {
    if (value != null && !unusable(value)) element.setAttribute(key, value);
    return;
  }
  if (BOOLEAN.has(key)) {
    if (value && !unusable(value)) element.setAttribute(key, '');
    return;
  }
  const namespaced = NAMESPACED.get(key);
  if (namespaced !== undefined) {
    if (value != null && !unusable(value) && typeof value !== 'boolean') element.setAttributeNS(namespaced[0], namespaced[1], value);
    return;
  }
  if (key.length > 2 && (key[0] === 'o' || key[0] === 'O') && (key[1] === 'n' || key[1] === 'N')) {
    // React listens through its root; here the handler is attached to the element itself.
    if (typeof value === 'function' && /^on[A-Z]/.test(key)) element.addEventListener(key.slice(2).toLowerCase(), value);
    return;
  }
  setValueForAttribute(element, ALIASES.get(key) ?? key, value);
}

function render(type, props) {
  if (typeof type === 'function') {
    if (type.prototype?.isReactComponent) throw new Error('class components are not supported as glyphs');
    return type(props);
  }
  if (type !== null && typeof type === 'object' && type.$$typeof === MEMO) return render(type.type, props);
  if (type !== null && typeof type === 'object' && type.$$typeof === FORWARD_REF) return type.render(props, null);
  throw new Error(`unsupported glyph element type ${String(type?.$$typeof ?? typeof type)}`);
}

/** React's host context: an element's namespace follows its parent's (getChildHostContextProd). */
function elementNamespace(parent, type) {
  if (parent === HTML_NS) return type === 'svg' ? SVG_NS : type === 'math' ? MATH_NS : HTML_NS;
  return parent;
}
const childNamespace = (own, type) => own === SVG_NS && type === 'foreignObject' ? HTML_NS : own;

function build(node, doc, namespace, out) {
  if (node === null || node === undefined || typeof node === 'boolean') return;
  if (typeof node === 'string' || typeof node === 'number' || typeof node === 'bigint') {
    out.push(doc.createTextNode(String(node)));
    return;
  }
  if (Array.isArray(node) || (typeof node === 'object' && typeof node[Symbol.iterator] === 'function')) {
    for (const child of node) build(child, doc, namespace, out);
    return;
  }
  if (typeof node !== 'object' || !ELEMENT_TYPES.has(node.$$typeof)) throw new Error('a glyph must render React elements or text');
  const {type, props} = node;
  if (type === FRAGMENT) { build(props.children, doc, namespace, out); return; }
  if (typeof type !== 'string') { build(render(type, props), doc, namespace, out); return; }
  const own = elementNamespace(namespace, type);
  const element = own === HTML_NS ? doc.createElement(type) : doc.createElementNS(own, type);
  for (const key in props) if (Object.hasOwn(props, key)) setProp(element, type, key, props[key]);
  const html = props.dangerouslySetInnerHTML;
  if (html != null) {
    if (typeof html !== 'object' || !('__html' in html)) throw new Error('dangerouslySetInnerHTML expects {__html}');
    if (html.__html != null) {
      if (props.children != null) throw new Error('children and dangerouslySetInnerHTML cannot both be set');
      element.innerHTML = html.__html;
    }
  } else {
    const children = [];
    build(props.children, doc, childNamespace(own, type), children);
    for (const child of children) element.appendChild(child);
  }
  out.push(element);
}

/**
 * Attachment that renders an original-style glyph into its icon seat; nothing for a token or a Svelte glyph.
 * @param icon - the candidate's `icon`.
 * @param props - the seat's icon props (`{size}`).
 * @returns a Svelte attachment for the seat element.
 */
export function elementGlyph(icon, props) {
  return seat => {
    if (icon === undefined || glyphRenderer(icon) !== 'element') return;
    let nodes;
    try {
      const out = [];
      build(render(icon, props), seat.ownerDocument, HTML_NS, out);
      nodes = out;
    } catch (cause) {
      const error = new Error('[ui-input-trigger] candidate icon rejected: an original-style (React) glyph must render '
        + 'static elements; hooks, context and lazy components need React, which the product does not ship', {cause});
      seat.setAttribute('data-glyph-rejected', '');
      console.error(error);
      (seat.ownerDocument.defaultView?.reportError ?? globalThis.reportError)?.(error);
      return () => { seat.removeAttribute('data-glyph-rejected'); };
    }
    for (const node of nodes) seat.appendChild(node);
    return () => { for (const node of nodes) node.remove(); };
  };
}
