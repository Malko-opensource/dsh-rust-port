<!-- Parity probe for the Svelte forms of the ui-primitives hooks (see primitives-hooks-parity.test.js). Callback
     arguments are closures reading the current prop, as the adapter table prescribes. -->
<script>
import {useDismissOnOutsidePointer,useModalLayer,useRowDragPreview,useAnchoredMaxHeight} from '../../app/src/primitives/hooks.svelte.js';
import {useCodeHighlighter} from '../../app/src/primitives/code-highlighting.svelte.js';
import {popupDomRef} from '../../app/src/primitives/popup-dom.svelte.js';
let {open=true,onDismiss,record,language='ts',expose}=$props();
const root=popupDomRef(), dialog=popupDomRef(), row=popupDomRef(), overlay=popupDomRef(), portal=popupDomRef();
useDismissOnOutsidePointer(root,()=>open,value=>onDismiss(value),portal);
useModalLayer(dialog,()=>open,()=>record('modal-close'));
const preview=useRowDragPreview('previewClass');
const maxHeight=useAnchoredMaxHeight(overlay,300,()=>open);
const highlighter=useCodeHighlighter(()=>language);
expose({preview,row:()=>row.current,highlight:code=>highlighter.current(code),maxHeight:()=>maxHeight.current});
</script>
<div bind:this={root.current}><button>inside</button></div>
{#if open}<div bind:this={dialog.current} role="dialog" aria-modal="true"><button>first</button><button>last</button></div>{/if}
<div bind:this={row.current} data-row-key="r1"><button>row</button></div>
<div bind:this={overlay.current}>overlay</div>
<div bind:this={portal.current} data-portal=""><button>in portal</button></div>
