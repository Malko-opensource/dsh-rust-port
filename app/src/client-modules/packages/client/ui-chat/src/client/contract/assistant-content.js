export function hasAssistantReplyContent(blocks) {
    return blocks.some((block) => {
        if (block.kind === 'reasoning' || block.kind === 'tool-call')
            return false;
        if (block.kind === 'text')
            return block.text.trim() !== '';
        return true;
    });
}
