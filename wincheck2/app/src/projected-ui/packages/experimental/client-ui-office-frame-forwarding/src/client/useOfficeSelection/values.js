export async function copyOfficeSelection(request) {
    const [plain, html] = await Promise.all([
        request.selection('text/plain;charset=utf-8'), request.selection('text/html'),
    ]);
    await navigator.clipboard.write([new ClipboardItem({
            'text/plain': new Blob([plain.text], { type: 'text/plain' }),
            'text/html': new Blob([html.text], { type: 'text/html' }),
        })]);
}
