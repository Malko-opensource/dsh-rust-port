import {nativeControlProps} from '../primitives/control-dom.js';

// These record fields reach the JSX div through its final spread. React emits
// them as custom string attributes, omitting boolean, function and symbol values.
const recordAttributes = new Set(['recordId','previewMarkdown','cacheRead','cacheWrite',
  'opensTurn','sourceSeq','messageSource','requestOnly','resultPreviewMarkdown','systemPromptDetail']);

export function cellAttributes(rest) {
  const props = nativeControlProps(rest);
  const html = props.dangerouslySetInnerHTML;
  if (html != null && (typeof html !== 'object' || !('__html' in html) || html.__html != null))
    throw new Error('TrajectoryCell owns its rendered children');
  for (const name of ['dangerouslySetInnerHTML','innerHTML','outerHTML','textContent','innerText',
    'suppressHydrationWarning','suppressContentEditableWarning']) delete props[name];
  for (const key of recordAttributes) {
    if (!Object.hasOwn(props,key)) continue;
    const value = props[key];
    props[key] = value == null || ['boolean','function','symbol'].includes(typeof value) ? undefined : String(value);
  }
  // React focus/blur use the bubbling DOM events, including focus from a child.
  for (const [name, event] of [['onFocus','onfocusin'],['onBlur','onfocusout'],
    ['onFocusCapture','onfocusincapture'],['onBlurCapture','onfocusoutcapture']]) {
    if (!Object.hasOwn(rest,name)) continue;
    delete props[name.toLowerCase()];
    props[event] = rest[name];
  }
  return props;
}
