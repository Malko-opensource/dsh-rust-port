// React's onChange of a text field (textarea or text-like input) for the ports that keep a native field: React reports
// a change on the `input` and the `change` events alike (ChangeEventPlugin), and only when the field's value differs
// from its value tracker, the value last written through the `value` property (by Svelte or the component) or last
// reported. A typed edit reports once, on its input event; the change event a browser sends on blur finds the tracker
// current and reports nothing, while a script that writes the value through the prototype and sends `change` (as
// @testing-library's fireEvent.change does) reports, as it does in React.

/**
 * Attachment running `report` as React's onChange runs for the field it is attached to.
 * @param {(event: Event) => void} report - the handler, called with the native input or change event.
 * @returns {(node: HTMLInputElement | HTMLTextAreaElement) => () => void} the attachment.
 */
export function textChange(report) {
  return (node) => {
    let prototype = Object.getPrototypeOf(node);
    let property;
    while (prototype !== null && property === undefined) {
      property = Object.getOwnPropertyDescriptor(prototype, 'value');
      prototype = Object.getPrototypeOf(prototype);
    }
    let tracked = property.get.call(node);
    Object.defineProperty(node, 'value', {
      configurable: true, enumerable: true,
      get() { return property.get.call(this); },
      set(value) { tracked = String(value ?? ''); property.set.call(this, value); },
    });
    const listener = (event) => {
      const now = property.get.call(node);
      if (now === tracked) return;
      tracked = now;
      report(event);
    };
    node.addEventListener('input', listener);
    node.addEventListener('change', listener);
    return () => {
      node.removeEventListener('input', listener);
      node.removeEventListener('change', listener);
      delete node.value;
    };
  };
}
