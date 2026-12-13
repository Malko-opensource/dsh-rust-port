export function observeOutsidePointer(root, open, setOpen, portal) {
        if (!open)
            return;
        const closeOutside = (event) => {
            if (event.target instanceof Node
                && root.current?.contains(event.target) !== true
                && portal?.current?.contains(event.target) !== true) {
                setOpen(false);
            }
        };
        document.addEventListener('pointerdown', closeOutside);
        return () => { document.removeEventListener('pointerdown', closeOutside); };
    }
