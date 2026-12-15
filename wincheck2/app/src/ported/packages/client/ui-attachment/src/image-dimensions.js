function singleFit(dimensions) {
    const natural = dimensions.width / dimensions.height;
    const ratio = Math.min(4, Math.max(0.25, natural));
    const box = ratio >= 1 ? { width: 240, height: 240 / ratio } : { width: 240 * ratio, height: 240 };
    const scale = Math.min(1, dimensions.width / box.width, dimensions.height / box.height);
    return {
        width: Math.max(1, Math.round(box.width * scale)),
        height: Math.max(1, Math.round(box.height * scale)),
        objectPosition: natural < 0.25 ? 'center top' : natural > 4 ? 'left center' : 'center',
    };
}
function dimensionsOf(image) {
    if ('attachment' in image)
        return image.attachment;
    return image.preview.width !== undefined && image.preview.height !== undefined
        ? { width: image.preview.width, height: image.preview.height }
        : undefined;
}
export { singleFit, dimensionsOf };
