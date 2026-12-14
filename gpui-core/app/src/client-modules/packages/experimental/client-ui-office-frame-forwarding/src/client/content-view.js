export function measureContentView(mount, document, zoom) {
    const bounds = mount.getBoundingClientRect(), content = document.getBoundingClientRect(), scale = zoom / 15;
    return { x: (bounds.left - content.left) / scale, y: (bounds.top - content.top) / scale, scale };
}
export function contentPoint(view, mount, clientX, clientY) {
    return { x: view.x + (clientX - mount.left) / view.scale, y: view.y + (clientY - mount.top) / view.scale };
}
