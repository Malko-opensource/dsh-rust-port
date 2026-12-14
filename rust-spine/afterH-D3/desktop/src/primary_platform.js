(function (hostPlatform) {
    if (window.top !== window)
        return;
    function markDocumentPlatform() {
        const mark = () => { document.documentElement.dataset.platform = hostPlatform; };
        const root = document.documentElement;
        if (root === null)
            window.addEventListener('DOMContentLoaded', mark);
        else
            mark();
    }
    ;
    markDocumentPlatform();
})
