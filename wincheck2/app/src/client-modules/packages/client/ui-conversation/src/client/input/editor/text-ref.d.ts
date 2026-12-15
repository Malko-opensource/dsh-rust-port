import type { EditorConfig, LexicalEditor, SerializedTextNode } from 'lexical';
import { TextNode } from 'lexical';
export type SerializedTextRefNode = SerializedTextNode;
export declare class TextRefNode extends TextNode {
    static getType(): string;
    static clone(node: TextRefNode): TextRefNode;
    static importJSON(json: SerializedTextRefNode): TextRefNode;
    exportJSON(): SerializedTextRefNode;
    createDOM(config: EditorConfig): HTMLElement;
    isTextEntity(): true;
    canInsertTextBefore(): boolean;
}
export declare function registerTextRefDecoration(editor: LexicalEditor, lexiconOf: () => ReadonlyMap<'/' | '@', readonly string[]>): () => void;
export declare function rescanTextRefs(editor: LexicalEditor): void;
