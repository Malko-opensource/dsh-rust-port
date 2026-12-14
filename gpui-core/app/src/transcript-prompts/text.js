function extractTextContent(content, options) {
    let texts = content.filter(block => block.type === 'text').map(block => block.text);
    if (options?.trim === true)
        texts = texts.map(text => text.trim()).filter(Boolean);
    return texts.join(options?.separator ?? '');
}
export { extractTextContent };
