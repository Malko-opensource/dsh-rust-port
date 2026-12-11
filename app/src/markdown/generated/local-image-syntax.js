import { classifyFileType } from "../../ported/packages/client/ui-primitives/src/client/file-classification.js";
export function recoverLocalImages(root, source) {
    const visit = (node) => {
        if (node.type === 'paragraph' && node.children.length === 1) {
            const [child] = node.children;
            if (child.type === 'text' && child.position !== undefined
                && source.slice(child.position.start.offset, child.position.end.offset) === child.value) {
                const pattern = /^!\[([^\]\n]*)\]\(((?:\/(?!\/)|\.{1,2}\/|[a-z]:[\\/])[^\n<>()[\]"']+\.[a-z\d]+)\)$/iu;
                const match = pattern.exec(child.value);
                if (match !== null && match[2].includes(' ') && classifyFileType(match[2]) === 'image') {
                    node.children = [{ type: 'image', alt: match[1], url: match[2], position: child.position }];
                }
            }
        }
        else if ('children' in node) {
            for (const child of node.children)
                visit(child);
        }
    };
    visit(root);
    return root;
}
