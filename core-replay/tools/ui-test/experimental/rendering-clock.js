// A rendering clock the test controls. jsdom runs the HTML "update the rendering" focus fixup (a focused element that is
// no longer focusable loses focus) on its own ~16 ms interval, so whether it runs before a step's snapshot depends on how
// long each framework's settling takes. `controlRendering()` takes that fixup off jsdom's interval; `frame()` runs the
// real jsdom fixup at a point the test chooses, the same in both frameworks.
import {createRequire} from 'node:module';
const require=createRequire(import.meta.url);
const {focusFixup}=require('jsdom/lib/jsdom/living/helpers/focusing.js');
const idlUtils=require('jsdom/lib/generated/idl/utils.js');

/** Hold jsdom's focus fixup until `frame()`. @returns {{frame(): void, pending(): boolean, restore(): void}} */
export function controlRendering() {
  const window=document.defaultView;
  const own=Object.getOwnPropertyDescriptor(window,'_requestFocusFixup');
  let pending=false;
  window._requestFocusFixup=()=>{pending=true;};
  return {
    frame() {
      if(!pending) return;
      pending=false;
      focusFixup(idlUtils.implForWrapper(document));
    },
    pending:()=>pending,
    restore() {
      if(own) Object.defineProperty(window,'_requestFocusFixup',own); else delete window._requestFocusFixup;
    },
  };
}
