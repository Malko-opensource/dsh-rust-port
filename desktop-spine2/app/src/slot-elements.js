// The pinned slot dispatcher emits anchors and fragments with original keys.
// Entry bodies and fallbacks are Svelte snippets supplied by the owning slot.
export const fragment = Symbol('slot fragment');
export const SlotOutlet = Symbol('child slot');

export const FactoryOutlet = Symbol('factory outlet');

export function element(tag, attributes, ...children) {
  if (tag === SlotOutlet || tag === FactoryOutlet) return attributes;
  if (typeof tag === 'function') {
    const content = children.length < 2 ? children[0] : element(fragment,null,...children);
    return tag({...attributes,children:content});
  }
  if (tag !== 'div' && tag !== 'span' && tag !== fragment) throw Error('Unknown slot anchor');
  const {key, style, ...attrs} = attributes ?? {};
  if (style && Object.keys(style).some(name => name !== 'display')) throw Error('Unknown slot anchor style');
  if (style) attrs.style = 'display: ' + style.display + ';';
  return {kind:tag === fragment ? 'fragment' : 'anchor', tag, key, attrs,
    children:children.flat(Infinity).filter(child => child != null)};
}
export const slotEnvironment = Symbol('renderer slot environment');
