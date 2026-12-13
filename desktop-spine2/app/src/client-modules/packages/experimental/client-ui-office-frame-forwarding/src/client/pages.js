export function pageRectangles(rectangles) {
    return rectangles.split(';').map((rectangle) => {
        const values = rectangle.split(',').map(Number);
        const [x, y, width, height] = values;
        if (values.length !== 4 || x === undefined || y === undefined || width === undefined || height === undefined
            || values.some(value => !Number.isFinite(value)) || width <= 0 || height <= 0)
            throw new Error('Invalid Office page rectangle.');
        return { x, y, width, height };
    });
}
export function pageClipPath(rectangles, zoom) {
    const paths = pageRectangles(rectangles).map((rectangle) => {
        const x = (rectangle.x * zoom) / 15, y = (rectangle.y * zoom) / 15;
        const width = (rectangle.width * zoom) / 15, height = (rectangle.height * zoom) / 15;
        return `M${x} ${y}h${width}v${height}h${-width}Z`;
    });
    return `path('${paths.join(' ')}')`;
}
