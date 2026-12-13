import clsx from 'clsx';
import css from './RowDragPreview.module.css';
export function createRowDragPreview(className, inheritedProperties) {
    const current = { current: null };
    const dragging = { current: false };
    const preview = (() => {
        const clear = () => {
            const wasDragging = dragging.current;
            dragging.current = false;
            current.current?.remove();
            current.current = null;
            return wasDragging;
        };
        return {
            clear,
            start: (event, row = event.currentTarget) => {
                clear();
                dragging.current = true;
                const rect = row.getBoundingClientRect();
                const style = getComputedStyle(row);
                const copy = row.cloneNode(true);
                copy.removeAttribute('data-row-key');
                copy.tabIndex = -1;
                for (const control of copy.querySelectorAll('button, a[href], input, select, textarea, [tabindex], [contenteditable]'))
                    control.tabIndex = -1;
                copy.style.color = style.color;
                copy.style.paddingInlineStart = style.paddingInlineStart;
                const image = row.ownerDocument.createElement('div');
                image.className = clsx(css.preview, className);
                image.inert = true;
                image.setAttribute('aria-hidden', 'true');
                inheritedProperties?.forEach((property) => {
                    image.style.setProperty(property, style.getPropertyValue(property));
                });
                Object.assign(image.style, {
                    left: `${String(-rect.width)}px`, width: `${String(rect.width)}px`,
                    height: `${String(rect.height)}px`, font: style.font,
                });
                image.append(copy);
                row.ownerDocument.body.append(image);
                current.current = image;
                try {
                    event.dataTransfer.setDragImage(image, event.clientX - rect.left, event.clientY - rect.top);
                }
                catch (_error) {
                    // Browsers may reject a custom image; retain native dragging without the copy.
                    image.remove();
                    current.current = null;
                }
            },
        };
    })();
    return { value: preview, dispose: () => { preview.clear(); } };
}
