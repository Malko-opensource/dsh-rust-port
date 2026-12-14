(function (fullscreen) {
    if (window.top !== window)
        return;
    ((_event, fullscreen) => {
        const root = document.documentElement;
        if (root === null)
            return;
        if (fullscreen)
            root.dataset.fullscreen = 'true';
        else
            delete root.dataset.fullscreen;
    })(undefined, fullscreen);
})
