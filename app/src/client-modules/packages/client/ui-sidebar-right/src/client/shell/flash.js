export function flashPane(root, flash) {
    if (root === null || flash === undefined)
        return undefined;
    const pane = root.querySelector(`[data-dockkit-pane="${flash.paneId}"], [data-dockkit-float="${flash.paneId}"]`);
    if (pane === null)
        return undefined;
    let started;
    const start = (event) => { if (event.target === pane)
        started = event.animationName; };
    const end = (event) => { if (event.target === pane && event.animationName === started)
        clear(); };
    const clear = () => {
        pane.removeEventListener('animationstart', start);
        pane.removeEventListener('animationend', end);
        pane.removeEventListener('animationcancel', end);
        delete pane.dataset.sidebarRightFlash;
    };
    pane.dataset.sidebarRightFlash = flash.serial % 2 === 0 ? 'even' : 'odd';
    pane.addEventListener('animationstart', start);
    pane.addEventListener('animationend', end);
    pane.addEventListener('animationcancel', end);
    return clear;
}
