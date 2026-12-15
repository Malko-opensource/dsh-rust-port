import clsx from 'clsx';
import { TextNode } from 'lexical';
import { registerLexicalTextEntity } from '@lexical/text';
import { mergeRegister } from '@lexical/utils';
import { $getRoot, HISTORY_MERGE_TAG } from 'lexical';
import { scanTextRefs } from "../../../../../../../../ported/packages/client/ui-conversation/src/client/input/decorations.ts";
import css from "./composer-editor.module.css.js";
export class TextRefNode extends TextNode {
    static getType() {
        return 'composer-text-ref';
    }
    static clone(node) {
        return new TextRefNode(node.__text, node.__key);
    }
    static importJSON(json) {
        const node = new TextRefNode(json.text);
        node.setFormat(json.format);
        node.setDetail(json.detail);
        node.setMode(json.mode);
        node.setStyle(json.style);
        return node;
    }
    exportJSON() {
        return {
            ...super.exportJSON(),
            type: 'composer-text-ref',
        };
    }
    createDOM(config) {
        const el = super.createDOM(config);
        el.className = clsx(el.className, css.reference, css.textRef, this.getTextContent().startsWith('/') && css.openable);
        el.setAttribute('spellcheck', 'false');
        el.setAttribute('data-composer-text-ref', '');
        return el;
    }
    isTextEntity() {
        return true;
    }
    canInsertTextBefore() {
        return true;
    }
}
function $growTextRef(node, getMatch) {
    const textRef = node.getPreviousSibling();
    if (!(textRef instanceof TextRefNode))
        return;
    const length = textRef.getTextContentSize();
    const match = getMatch(textRef.getTextContent() + node.getTextContent());
    if (match === null || match.end <= length)
        return;
    if (match.end - length < node.getTextContentSize())
        node.splitText(match.end - length);
    textRef.mergeWithSibling(node.getLatest());
}
export function registerTextRefDecoration(editor, lexiconOf) {
    const getMatch = (text) => {
        const range = scanTextRefs(text, lexiconOf())[0];
        return range === undefined ? null : { start: range.start, end: range.end };
    };
    return mergeRegister(editor.registerNodeTransform(TextNode, (node) => { $growTextRef(node, getMatch); }), ...registerLexicalTextEntity(editor, getMatch, TextRefNode, node => new TextRefNode(node.getTextContent())));
}
export function rescanTextRefs(editor) {
    editor.update(() => {
        for (const node of $getRoot().getAllTextNodes())
            node.markDirty();
    }, { tag: HISTORY_MERGE_TAG });
}
