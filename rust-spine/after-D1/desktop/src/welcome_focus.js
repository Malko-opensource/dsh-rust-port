"use strict";
(() => {
    const body = document.body;
    const previous = body.getAttribute('tabindex');
    body.tabIndex = -1;
    body.focus({ preventScroll: true });
    if (previous === null)
        body.removeAttribute('tabindex');
    else
        body.setAttribute('tabindex', previous);
})();
