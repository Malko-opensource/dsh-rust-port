// Candidate glyphs contributed in the original's form. The pinned candidate contract (ui-input-trigger types.ts:61,
// InputTriggerCandidate.icon) takes a glyph token or "an icon component from the shared icon set", which in the
// original is a React component: `(props: IconProps) => JSX.Element`, such as ui-primitives' productIcon glyphs
// (icons/index.tsx:17) and its artwork components. A command contribution's `icon` (ui-commands) carries the same form
// into the slash menu. The product's own icon set is Svelte components; a contribution written against the original
// contract supplies a React function component instead, which Svelte would call as `(anchor, props)` and which then
// renders nothing.
//
// Calling conventions tell the two apart: a compiled Svelte component takes `(anchor, props)` (two parameters for any
// component with props, such as every product icon), a React function component takes `(props)` alone; React's memo
// and forwardRef wrappers are objects marked with `$$typeof`. An original-style glyph is rendered here without React:
// the component is called with the seat's props and the static element tree it returns (host elements, fragments,
// nested function components, text) is built as DOM the way react-dom writes it (attribute aliases, SVG namespace,
// className, style). A glyph that needs React itself (hooks, context, lazy, suspense) throws outside a React render; it
// is rejected explicitly with a console error and the row keeps an empty icon seat, as a failed glyph has no fallback.
const ELEMENT_TYPES = new Set([Symbol.for('react.transitional.element'), Symbol.for('react.element')]);
const FRAGMENT = Symbol.for('react.fragment');
const MEMO = Symbol.for('react.memo');
const FORWARD_REF = Symbol.for('react.forward_ref');
const SVG_NS = 'http://www.w3.org/2000/svg';
const HTML_NS = 'http://www.w3.org/1999/xhtml';
const XLINK_NS = 'http://www.w3.org/1999/xlink';
const XML_NS = 'http://www.w3.org/XML/1998/namespace';

// react-dom's attribute aliases (react-dom-client `aliases`) and namespaced SVG attributes.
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
const NAMESPACED = new Map([['xlinkActuate', [XLINK_NS, 'xlink:actuate']], ['xlinkArcrole', [XLINK_NS, 'xlink:arcrole']],
  ['xlinkHref', [XLINK_NS, 'xlink:href']], ['xlinkRole', [XLINK_NS, 'xlink:role']], ['xlinkShow', [XLINK_NS, 'xlink:show']],
  ['xlinkTitle', [XLINK_NS, 'xlink:title']], ['xlinkType', [XLINK_NS, 'xlink:type']], ['xmlBase', [XML_NS, 'xml:base']],
  ['xmlLang', [XML_NS, 'xml:lang']], ['xmlSpace', [XML_NS, 'xml:space']]]);
const SKIPPED = new Set(['children', 'key', 'ref', 'dangerouslySetInnerHTML', 'suppressContentEditableWarning',
  'suppressHydrationWarning', 'defaultValue', 'defaultChecked']);
// react-dom's unitless style properties (isUnitlessNumber) that glyph artwork can carry.
const UNITLESS = new Set(['animationIterationCount', 'aspectRatio', 'borderImageOutset', 'borderImageSlice', 'borderImageWidth',
  'boxFlex', 'boxFlexGroup', 'boxOrdinalGroup', 'columnCount', 'columns', 'flex', 'flexGrow', 'flexPositive', 'flexShrink',
  'flexNegative', 'flexOrder', 'gridArea', 'gridRow', 'gridRowEnd', 'gridRowSpan', 'gridRowStart', 'gridColumn',
  'gridColumnEnd', 'gridColumnSpan', 'gridColumnStart', 'fontWeight', 'lineClamp', 'lineHeight', 'opacity', 'order',
  'orphans', 'scale', 'tabSize', 'widows', 'zIndex', 'zoom', 'fillOpacity', 'floodOpacity', 'stopOpacity', 'strokeDasharray',
  'strokeDashoffset', 'strokeMiterlimit', 'strokeOpacity', 'strokeWidth', 'MozAnimationIterationCount', 'MozBoxFlex',
  'MozBoxFlexGroup', 'MozLineClamp', 'msAnimationIterationCount', 'msFlex', 'msZoom', 'msFlexGrow', 'msFlexNegative',
  'msFlexOrder', 'msFlexPositive', 'msFlexShrink', 'msGridColumn', 'msGridColumnSpan', 'msGridRow', 'msGridRowSpan',
  'WebkitAnimationIterationCount', 'WebkitBoxFlex', 'WebKitBoxFlexGroup', 'WebkitBoxOrdinalGroup', 'WebkitColumnCount',
  'WebkitColumns', 'WebkitFlex', 'WebkitFlexGrow', 'WebkitFlexPositive', 'WebkitFlexShrink', 'WebkitLineClamp']);

/**
 * Whether a candidate icon is an original-style (React) component rather than a product Svelte component.
 * @param icon - the candidate's `icon`.
 * @returns true for a React memo/forwardRef object or a one-parameter function component.
 */
export function isElementGlyph(icon) {
  if (icon === null || icon === undefined) return false;
  if (typeof icon === 'object') return icon.$$typeof === MEMO || icon.$$typeof === FORWARD_REF;
  return typeof icon === 'function' && icon.length <= 1;
}

function render(type, props) {
  if (typeof type === 'function') return type(props);
  if (type !== null && typeof type === 'object' && type.$$typeof === MEMO) return render(type.type, props);
  if (type !== null && typeof type === 'object' && type.$$typeof === FORWARD_REF) return type.render(props, null);
  throw new Error(`unsupported glyph component type ${String(type?.$$typeof ?? typeof type)}`);
}

function styleValue(name, value) {
  if (typeof value === 'number' && value !== 0 && !name.startsWith('--') && !UNITLESS.has(name)) return `${value}px`;
  return String(value).trim();
}

function setProp(element, key, value) {
  if (SKIPPED.has(key) || value === undefined || value === null) return;
  if (key === 'style') {
    if (typeof value !== 'object') return;
    for (const [name, raw] of Object.entries(value)) {
      if (raw === null || raw === undefined || typeof raw === 'boolean' || raw === '') continue;
      if (name.startsWith('--')) element.style.setProperty(name, styleValue(name, raw));
      else element.style[name] = styleValue(name, raw);
    }
    return;
  }
  if (/^on[A-Z]/.test(key)) {
    if (typeof value === 'function') element.addEventListener(key.slice(2).toLowerCase(), value);
    return;
  }
  if (typeof value === 'function' || typeof value === 'symbol') return;
  const namespaced = NAMESPACED.get(key);
  const name = key === 'className' ? 'class' : ALIASES.get(key) ?? key;
  const dataOrAria = name.startsWith('data-') || name.startsWith('aria-');
  if (typeof value === 'boolean' && !dataOrAria) {
    if (!value) return;
    value = '';
  }
  if (namespaced !== undefined) element.setAttributeNS(namespaced[0], namespaced[1], String(value));
  else element.setAttribute(name, String(value));
}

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
  if (typeof node !== 'object' || !ELEMENT_TYPES.has(node.$$typeof)) {
    throw new Error('a glyph must return React elements, text, or nothing');
  }
  const {type, props} = node;
  if (type === FRAGMENT) {
    build(props.children, doc, namespace, out);
    return;
  }
  if (typeof type !== 'string') {
    build(render(type, props), doc, namespace, out);
    return;
  }
  const own = type === 'svg' ? SVG_NS : namespace === SVG_NS && type !== 'foreignObject' ? SVG_NS : namespace;
  const element = own === SVG_NS ? doc.createElementNS(SVG_NS, type) : doc.createElement(type);
  for (const [key, value] of Object.entries(props)) setProp(element, key, value);
  const inner = props.dangerouslySetInnerHTML?.__html;
  if (inner !== undefined && inner !== null) element.innerHTML = String(inner);
  else {
    const children = [];
    build(props.children, doc, type === 'foreignObject' ? HTML_NS : own, children);
    for (const child of children) element.appendChild(child);
  }
  out.push(element);
}

/**
 * Attachment that renders an original-style glyph into its icon seat; nothing for any other icon.
 * @param icon - the candidate's `icon`.
 * @param props - the seat's icon props (`{size}`).
 * @returns a Svelte attachment for the seat element.
 */
export function elementGlyph(icon, props) {
  return seat => {
    if (!isElementGlyph(icon)) return;
    let nodes = [];
    try {
      const out = [];
      build(render(icon, props), seat.ownerDocument, seat.namespaceURI === SVG_NS ? SVG_NS : HTML_NS, out);
      nodes = out;
    } catch (error) {
      console.error('[ui-input-trigger] candidate icon rejected: an original-style glyph must render static elements', error);
      return;
    }
    for (const node of nodes) seat.appendChild(node);
    return () => { for (const node of nodes) node.remove(); };
  };
}
