<!--
  Stateful owners for primitives-stateful-parity.test.js: the same owner logic as the React owners in that file.
  scenario: 'menu-modal' | 'modal-risk' | 'modal-autofocus' | 'nested-capture' | 'input-text' | 'input-number' | 'input-checkbox' | 'portal'
  | 'nested-capture-stop' | 'input-checkbox-reset' | 'input-checkbox-prevented' | 'checkbox-reset' | 'checkbox-prevented'
  | 'input-checkbox-stopped' | 'input-checkbox-stop-only' | 'checkbox-stopped' | 'input-checkbox-writes' | 'input-checkbox-default' | 'radio-declined'
  | 'radio-renamed' | 'radio-empty-name' | 'checkbox-reads-cancel-bubble' | 'checkbox-intermediate-listener'
  | 'modal-click-owner' | 'modal-click-owner-throws' | 'hovercard-click-owner' | 'file-link-preview-click-owner'
  | 'hovercard-mouse-owner' | 'file-link-preview-mouse-owner' | 'hovercard-nested-capture' | 'hovercard-nested-crossing'
  | 'modal-mouse-owner' | 'animated-rows-portal-arm' | 'modal-secondary-click-capture' | 'animated-rows-portal-key'
  | 'animated-rows-modal-stop' | 'hovercard-inline-nested-blur' | 'modal-secondary-click-translated'
  | 'plain-svelte-root' | 'hovercard-inline-nested-blur-stopped' | 'input-checkbox-throws' | 'input-text-throws'
-->
<script>
import Menu from '../../app/src/primitives/Menu.svelte';
import Modal from '../../app/src/primitives/Modal.svelte';
import RiskConfirmation from '../../app/src/primitives/RiskConfirmation.svelte';
import Input from '../../app/src/primitives/Input.svelte';
import ImageLightbox from '../../app/src/primitives/ImageLightbox.svelte';
import DocumentPortal from '../../app/src/primitives/DocumentPortal.svelte';
import Checkbox from '../../app/src/primitives/Checkbox.svelte';
import { on } from 'svelte/events';
import HoverCard from '../../app/src/primitives/HoverCard.svelte';
import FileLinkPreview from '../../app/src/markdown/FileLinkPreview.svelte';
import AnimatedRows from '../../app/src/primitives/AnimatedRows.svelte';
// A translated React onClick/onClickCapture skips a secondary-button click (control-dom.js primaryClick).
import { primaryClick } from '../../app/src/primitives/control-dom.js';
let { scenario, log } = $props();
let menu = $state(false), dialog = $state(false), risk = $state(false), text = $state('a'), checked = $state(false);
const capture = name => event => { log(name + ':' + event.key); };
const owner = event => { log('owner:' + event.type + ':' + (event.key ?? event.button)); };
const stop = name => event => { log(name + ':' + event.key); event.stopPropagation(); };
const prevent = event => { log('click:' + event.target.checked); event.preventDefault(); };
const change = event => { log(event.type + ':' + event.target.checked); };
const stopAndPrevent = event => { log('click:' + event.target.checked); event.stopPropagation(); event.preventDefault(); };
const stopOnly = event => { log('click:' + event.target.checked); event.stopPropagation(); };
const writeBack = event => { log('click:' + event.target.checked); event.target.checked = false; };
let defaultOn = $state(false), choice = $state('a'), rows = $state(['a', 'b']);
const readsCancelBubble = event => { log('before:' + event.target.checked); void event.cancelBubble; event.target.checked = false; log('after:' + event.target.checked); };
const outerWrites = event => { log('outer:' + event.target.checked); event.target.checked = false; };
const onNoop = node => on(node, 'click', () => {});
const declineB = event => { log(event.type + ':' + event.target.value + ':' + event.target.checked); if (event.target.value !== 'b') choice = event.target.value; };
</script>
{#snippet rowList()}<button type="button" onclick={() => { rows = ['b']; }}>Remove</button><AnimatedRows className="rows" role="list" label="Rows" rowKeys={rows} ready={true} resetKey="x">{#snippet children()}{#each rows as row (row)}<div data-row-key={row}>{#if row === 'a'}<HoverCard inline={true} openDelayMs={0}>{#snippet anchor()}<a href="#row">row a</a>{/snippet}{#snippet content()}<span>row card</span>{/snippet}</HoverCard>{:else}row b{/if}</div>{/each}{/snippet}</AnimatedRows>{/snippet}
{#if scenario === 'menu-modal'}
<Menu open={menu} items={[{ id: 'delete', label: 'Delete' }]} onSelect={() => { menu = false; dialog = true; }} onClose={() => { menu = false; }}>{#snippet anchor()}<button type="button" onclick={() => { menu = true; }}>Actions</button>{/snippet}</Menu><Modal open={dialog} title="Delete?" closeLabel="Close" onClose={() => { dialog = false; }}>{#snippet footer()}<button type="button">Cancel</button>{/snippet}</Modal>
{:else if scenario === 'modal-risk'}
<Modal open={true} title="Tree" closeLabel="Close" onClose={() => {}}>{#snippet children()}<button type="button" onclick={() => { risk = true; }}>Delete tree</button>{/snippet}</Modal><RiskConfirmation open={risk} title="Delete?" description="Gone for good" acknowledgeLabel="I understand" cancelLabel="Cancel" closeLabel="Close" confirmLabel="Delete" acknowledged={false} onAcknowledgedChange={() => {}} onCancel={() => { risk = false; }} onConfirm={() => {}} />
{:else if scenario === 'nested-capture'}
<Modal open={true} title="Outer" closeLabel="Close" onClose={() => log('outer close')} onKeyDownCapture={capture('outer')}>{#snippet children()}<Modal open={true} title="Inner" closeLabel="Close" onClose={() => log('inner close')} onKeyDownCapture={capture('inner')}>{#snippet children()}<Menu open={true} portal={true} items={[{ id: 'a', label: 'Alpha' }]} onSelect={() => {}} onClose={() => log('menu close')}>{#snippet anchor()}<button type="button">More</button>{/snippet}</Menu>{/snippet}</Modal>{/snippet}</Modal>
{:else if scenario === 'nested-capture-stop'}
<Modal open={true} title="Outer" closeLabel="Close" onClose={() => log('outer close')} onKeyDownCapture={stop('outer')}>{#snippet children()}<Modal open={true} title="Inner" closeLabel="Close" onClose={() => log('inner close')} onKeyDownCapture={capture('inner')}>{#snippet children()}<Menu open={true} portal={true} items={[{ id: 'a', label: 'Alpha' }]} onSelect={() => log('select')} onClose={() => log('menu close')}>{#snippet anchor()}<button type="button">More</button>{/snippet}</Menu>{/snippet}</Modal>{/snippet}</Modal>
{:else if scenario === 'modal-autofocus'}
<button type="button" onclick={() => { dialog = true; }}>Rename</button><Modal open={dialog} title="Rename" closeLabel="Close" onClose={() => { dialog = false; }}>{#snippet children()}<input aria-label="New name" data-modal-autofocus="" />{/snippet}</Modal>
{:else if scenario === 'lightbox'}
<button type="button" onclick={() => { dialog = true; }}>View</button>{#if dialog}<ImageLightbox src="data:image/png;base64,AA==" alt="pic" labels={{ dialog: 'Image', close: 'Close' }} onClose={() => { dialog = false; }} />{/if}
{:else if scenario === 'input-text'}
<Input aria-label="name" value={text} onChange={event => { log(event.type + ':' + event.target.value); const next = event.target.value; if (next !== 'skip') text = next.toUpperCase(); }} />
{:else if scenario === 'input-number'}
<Input aria-label="count" type="number" value={1} onChange={event => { log(event.type + ':' + event.target.value); }} />
{:else if scenario === 'input-checkbox'}
<Input aria-label="flag" type="checkbox" checked={checked} onChange={event => { log(event.type + ':' + event.target.checked); }} />
{:else if scenario === 'input-checkbox-throws'}
<Input aria-label="flag" type="checkbox" checked={false} onChange={event => { log(event.type + ':' + event.target.checked); throw new Error('change failed'); }} />
{:else if scenario === 'input-text-throws'}
<Input aria-label="name" value="a" onChange={event => { log(event.type + ':' + event.target.value); throw new Error('change failed'); }} />
{:else if scenario === 'input-checkbox-reset'}
<form><Input aria-label="flag" type="checkbox" checked={true} onChange={change} /></form>
{:else if scenario === 'input-checkbox-prevented'}
<Input aria-label="flag" type="checkbox" checked={false} onClick={prevent} onChange={change} />
{:else if scenario === 'checkbox-reset'}
<form><Checkbox label="Use" checked={true} onChange={next => log('change:' + next)} /></form>
{:else if scenario === 'checkbox-prevented'}
<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
<div onclick={prevent}><Checkbox label="Use" checked={false} onChange={next => log('change:' + next)} /></div>
{:else if scenario === 'input-checkbox-stopped'}
<Input aria-label="flag" type="checkbox" checked={false} onClick={stopAndPrevent} onChange={change} />
{:else if scenario === 'input-checkbox-stop-only'}
<Input aria-label="flag" type="checkbox" checked={false} onClick={stopOnly} onChange={change} />
{:else if scenario === 'checkbox-stopped'}
<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
<div onclick={stopAndPrevent}><Checkbox label="Use" checked={false} onChange={next => log('change:' + next)} /></div>
{:else if scenario === 'input-checkbox-writes'}
<Input aria-label="flag" type="checkbox" checked={false} onClick={writeBack} onChange={change} />
{:else if scenario === 'input-checkbox-default'}
<form><button type="button" onclick={() => { defaultOn = true; }}>Default on</button><Input aria-label="flag" type="checkbox" defaultChecked={defaultOn} onChange={change} /></form>
{:else if scenario === 'radio-declined'}
<form>{#each ['a', 'b'] as id (id)}<Input aria-label={id} type="radio" name="pick" value={id} checked={choice === id} onChange={event => { log(event.type + ':' + event.target.value + ':' + event.target.checked); if (event.target.value !== 'b') choice = event.target.value; }} />{/each}</form>
{:else if scenario === 'radio-renamed'}
<form>{#each ['a', 'b'] as id (id)}<Input aria-label={id} type="radio" name="pick" value={id} checked={choice === id} onChange={event => { event.target.name = 'other'; declineB(event); }} />{/each}</form>
{:else if scenario === 'radio-empty-name'}
<form>{#each ['a', 'b'] as id (id)}<Input aria-label={id} type="radio" name="" value={id} checked={choice === id} onChange={declineB} />{/each}</form>
{:else if scenario === 'checkbox-reads-cancel-bubble'}
<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
<div onclick={readsCancelBubble}><Checkbox label="Use" checked={false} onChange={next => log('change:' + next)} /></div>
{:else if scenario === 'checkbox-intermediate-listener'}
<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
<div onclick={outerWrites}><div {@attach onNoop}><Checkbox label="Use" checked={false} onChange={next => log('change:' + next)} /></div></div>
{:else if scenario === 'modal-click-owner'}
<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
<section onclick={event => log('pane:' + event.target.textContent)}><Modal open={true} title="Rename" closeLabel="Close" onClose={() => log('close')}>{#snippet children()}<button type="button" onclick={() => log('inside')}>Inside</button><button type="button" onclick={event => { log('stop'); event.stopPropagation(); }}>Stop</button><Checkbox label="Use" checked={false} onChange={next => log('change:' + next)} />{/snippet}</Modal></section>
{:else if scenario === 'modal-click-owner-throws'}
<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
<section onclick={() => log('outer')}><!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions --><article onclick={() => { log('throw'); throw new Error('owner failed'); }}><Modal open={true} title="Rename" closeLabel="Close" onClose={() => log('close')}>{#snippet children()}<button type="button" onclick={() => log('inside')}>Inside</button>{/snippet}</Modal></article></section>
{:else if scenario === 'hovercard-click-owner'}
<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
<section onclick={event => log('owner:' + event.target.textContent)}><HoverCard inline={true} openDelayMs={0}>{#snippet anchor()}<a href="#f">file.ts</a>{/snippet}{#snippet content()}<span><span>preview text</span><button type="button" onclick={event => { log('stop'); event.stopPropagation(); }}>Stop</button></span>{/snippet}</HoverCard></section>
{:else if scenario === 'file-link-preview-click-owner'}
<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
<section onclick={event => log('owner:' + event.target.textContent)}><FileLinkPreview openDelayMs={0}>{#snippet anchor()}<a href="#f">file.ts</a>{/snippet}{#snippet content()}<span><span>preview text</span><button type="button" onclick={event => { log('stop'); event.stopPropagation(); }}>Stop</button></span>{/snippet}</FileLinkPreview></section>
{:else if scenario === 'hovercard-mouse-owner'}
<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
<section onclick={owner} onmousedown={owner} onmouseup={owner} ondblclick={owner} oncontextmenu={owner} onmousemove={owner} onmouseover={owner} onmouseout={owner} onkeydown={owner} onkeyup={owner}><HoverCard inline={true} openDelayMs={0}>{#snippet anchor()}<a href="#f">file.ts</a>{/snippet}{#snippet content()}<span><span>preview text</span></span>{/snippet}</HoverCard></section>
{:else if scenario === 'file-link-preview-mouse-owner'}
<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
<section onclick={owner} onmousedown={owner} onmouseup={owner} ondblclick={owner} oncontextmenu={owner} onmousemove={owner} onmouseover={owner} onmouseout={owner} onkeydown={owner} onkeyup={owner}><FileLinkPreview openDelayMs={0}>{#snippet anchor()}<a href="#f">file.ts</a>{/snippet}{#snippet content()}<span><span>preview text</span></span>{/snippet}</FileLinkPreview></section>
{:else if scenario === 'modal-mouse-owner'}
<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions a11y_mouse_events_have_key_events -->
<section onclick={owner} onmousedown={owner} onmouseup={owner} ondblclick={owner} oncontextmenu={owner} onmousemove={owner} onmouseover={owner} onmouseout={owner} onkeydown={owner} onkeyup={owner}><Modal open={true} title="Rename" closeLabel="Close" onClose={() => log('close')}>{#snippet children()}<button type="button" onclick={primaryClick(event => log('inside:' + event.button))}>Inside</button><Checkbox label="Use" checked={false} onChange={next => log('change:' + next)} />{/snippet}</Modal></section>
{:else if scenario === 'modal-secondary-click-capture'}
<Modal open={true} title="Rename" closeLabel="Close" onClose={() => log('close')}>{#snippet children()}<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions --><div onclickcapture={() => log('capture')}><button type="button" onclick={() => log('target')}>Target</button></div>{/snippet}</Modal>
{:else if scenario === 'hovercard-inline-nested-blur-stopped'}
<HoverCard inline={true} openDelayMs={0}>{#snippet anchor()}<a href="#outer">outer</a>{/snippet}{#snippet content()}<span><HoverCard openDelayMs={0}>{#snippet anchor()}<a href="#inner">inner</a>{/snippet}{#snippet content()}<span onfocusout={event => { log('child blur'); event.stopPropagation(); }}><button type="button">Inner</button></span>{/snippet}</HoverCard></span>{/snippet}</HoverCard><button type="button">Outside</button>
{:else if scenario === 'plain-svelte-root'}
<button type="button" onclick={event => log('plain:' + event.button)}>Plain</button>
{:else if scenario === 'modal-secondary-click-translated'}
<Modal open={true} title="Rename" closeLabel="Close" onClose={() => log('close')}>{#snippet children()}<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions --><div onclickcapture={primaryClick(() => log('capture'))}><button type="button" onclick={primaryClick(() => log('target'))}>Target</button></div>{/snippet}</Modal>
{:else if scenario === 'animated-rows-portal-key'}
{@render rowList()}
{:else if scenario === 'animated-rows-modal-stop'}
<Modal open={true} title="Rows" closeLabel="Close" onClose={() => log('close')} onKeyDownCapture={event => { if (event.key === 'a') event.stopPropagation(); }}>{#snippet children()}{@render rowList()}{/snippet}</Modal>
{:else if scenario === 'hovercard-inline-nested-blur'}
<HoverCard inline={true} openDelayMs={0}>{#snippet anchor()}<a href="#outer">outer</a>{/snippet}{#snippet content()}<span><HoverCard openDelayMs={0}>{#snippet anchor()}<a href="#inner">inner</a>{/snippet}{#snippet content()}<span><button type="button">Inner</button></span>{/snippet}</HoverCard></span>{/snippet}</HoverCard><button type="button">Outside</button>
{:else if scenario === 'animated-rows-portal-arm'}
<button type="button" onclick={() => { rows = ['b']; }}>Remove</button><AnimatedRows className="rows" role="list" label="Rows" rowKeys={rows} ready={true} resetKey="x">{#snippet children()}{#each rows as row (row)}<div data-row-key={row}>{#if row === 'a'}<HoverCard inline={true} openDelayMs={0}>{#snippet anchor()}<a href="#row">row a</a>{/snippet}{#snippet content()}<span>row card</span>{/snippet}</HoverCard>{:else}row b{/if}</div>{/each}{/snippet}</AnimatedRows>
{:else if scenario === 'hovercard-nested-capture' || scenario === 'hovercard-nested-crossing'}
<HoverCard openDelayMs={0}>{#snippet anchor()}<a href="#outer">outer</a>{/snippet}{#snippet content()}<span><HoverCard openDelayMs={0}>{#snippet anchor()}<a href="#inner">inner</a>{/snippet}{#snippet content()}<span>inner text</span>{/snippet}</HoverCard></span>{/snippet}</HoverCard>
{:else if scenario === 'portal'}
<span>before</span><DocumentPortal>{#snippet children()}<p>ported</p>{/snippet}</DocumentPortal><span>after</span>
{/if}
