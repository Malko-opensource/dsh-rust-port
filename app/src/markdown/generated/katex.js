import { element, createElement } from "../elements.svelte.js";
import katex from "katex";
function styleObject(css) {
    const style = {};
    for (const declaration of css.split(';')) {
        const colon = declaration.indexOf(':');
        if (colon === -1)
            continue;
        const name = declaration.slice(0, colon).trim();
        const key = name.replace(/-([a-z])/g, (_, letter) => letter.toUpperCase());
        style[key] = declaration.slice(colon + 1).trim();
    }
    return style;
}
function domToReact(node, key) {
    if (node.nodeType === Node.TEXT_NODE)
        return node.textContent;
    if (node.nodeType !== Node.ELEMENT_NODE)
        return null;
    const element = node;
    const props = { key };
    for (const attribute of element.attributes) {
        if (attribute.name === 'class')
            props['className'] = attribute.value;
        else if (attribute.name === 'style')
            props['style'] = styleObject(attribute.value);
        else
            props[attribute.name] = attribute.value;
    }
    const children = [...element.childNodes].map(domToReact);
    return children.length === 0
        ? createElement(element.localName, props)
        : createElement(element.localName, props, ...children);
}
export function renderTexToReact(value, displayMode) {
    let html;
    try {
        html = katex.renderToString(value, { displayMode, throwOnError: true });
    }
    catch (error) {
        try {
            html = katex.renderToString(value, { displayMode, strict: 'ignore', throwOnError: false });
        }
        catch {
            return (element("span", { className: "katex-error", style: { color: '#cc0000' }, title: String(error) }, value));
        }
    }
    const parsed = new DOMParser().parseFromString(html, 'text/html');
    return [...parsed.body.childNodes].map(domToReact);
}
