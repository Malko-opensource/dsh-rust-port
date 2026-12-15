export function detailDocumentState(read) {
    if (read?.status === 'ready')
        return read.markdown === undefined ? { status: 'none' } : { status: 'found', markdown: read.markdown };
    return read?.status === 'error' ? read : { status: 'loading' };
}
