import { INSPECTOR_PREVIEW_LIMIT } from "../../../../../../../../ported/packages/experimental/session-inspector/src/client/views/format.ts";
export class AssistantLogStream {
    parent;
    blocks = new Map();
    count = 0;
    constructor(parent) {
        this.parent = parent;
    }
    get length() { return this.count; }
    append(chunk) {
        const index = this.count++;
        const key = `${this.parent}/chunk:${index}`;
        let position = index;
        let row = { key, parent: this.parent, depth: 1 };
        let header;
        let block;
        if (chunk.type === 'block-start') {
            block = {
                row: { ...row, disclosure: 'open' }, offset: index, children: 0,
                ...chunk.blockType === 'reasoning' ? { reasoningText: '' } : {},
            };
            row = block.row;
            this.blocks.set(chunk.index, block);
        }
        else {
            block = 'index' in chunk ? this.blocks.get(chunk.index) : undefined;
            if (block !== undefined) {
                position = block.offset + 1 + block.children++;
                row = { key, parent: block.row.key, depth: 2 };
                for (const following of this.blocks.values()) {
                    if (following.offset > block.offset)
                        following.offset++;
                }
                if (chunk.type === 'reasoning-delta' && block.reasoningText !== undefined) {
                    block.reasoningText = (block.reasoningText + chunk.text).slice(0, INSPECTOR_PREVIEW_LIMIT);
                }
                if (chunk.type === 'block-end') {
                    block.row = { ...block.row, disclosure: 'closed' };
                    header = { position: block.offset, row: block.row };
                }
            }
        }
        return { key, index, position, row, ...header === undefined ? {} : { header },
            ...block?.reasoningText === undefined ? {} : { collapsed: {
                    key: block.row.key,
                    summary: `blockType: reasoning${block.reasoningText === '' ? '' : ` · ${block.reasoningText}`}`.slice(0, INSPECTOR_PREVIEW_LIMIT),
                } } };
    }
}
