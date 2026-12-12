<script>
  import {ImagePreview} from '../projected-ui/packages/client/ui-primitives/src/client/ImagePreview/index.js';
  import DraggableImage from '../attachments/DraggableImage.svelte';
  import ImageLightbox from '../primitives/ImageLightbox.svelte';
  import {isSessionHoverSource} from './session-image-hover.js';
  import SessionInlineImage from './SessionInlineImage.svelte';
  import SessionImagePreview from './SessionImagePreview.svelte';
  import FileLinkPreview from './FileLinkPreview.svelte';
  import Nodes from './Nodes.svelte';
  import Mounted from './Mounted.svelte';
  import {Fragment,shikiOutput,readControl,widgetNames,attributes,keyedChildren,voidTags,svgNamespace,mathNamespace} from './elements.svelte.js';
  import {controlRef,controlAction,initialCheckboxDefault,primaryClick} from '../primitives/control-dom.js';
  import Tooltip from '../primitives/Tooltip.svelte';
  import StateDot from '../primitives/StateDot.svelte';
  import JsonBlock from '../primitives/JsonBlock.svelte';
  import {ReferenceIconRegular} from '../projected-ui/packages/client/ui-primitives/src/client/ReferenceIcon/index.js';
  import FoldToggle from '../ported/packages/client/ui-primitives/src/client/FoldToggle.svelte';
  import {IconChevronUpOutlineRegular,IconBrowseOutlineRegular,IconContextInjectionOutlineRegular,IconCheckOutlineRegular,IconCopyOutlineRegular,IconNowrapFillRegular,IconWrapFillRegular} from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';

  const icons = new Map([[widgetNames.IconBrowseOutlineRegular,IconBrowseOutlineRegular],[widgetNames.IconContextInjectionOutlineRegular,IconContextInjectionOutlineRegular],
    [widgetNames.ReferenceIconRegular,ReferenceIconRegular],[widgetNames.IconCheckOutlineRegular,IconCheckOutlineRegular],[widgetNames.IconCopyOutlineRegular,IconCopyOutlineRegular],
    [widgetNames.IconNowrapFillRegular,IconNowrapFillRegular],[widgetNames.IconWrapFillRegular,IconWrapFillRegular]]);
  let {node,namespace,attach,events}=$props();
  const type=$derived(node?.type);
  const props=$derived(node?.props);
  const instanceKey=$derived(node?.key===undefined?undefined:String(node.key));
  const ns=$derived(type==='svg'?svgNamespace:type==='math'?mathNamespace:namespace);
  const native=$derived(typeof type==='string'?attributes(props,ns):{});
  const currentRef=$derived(props?.ref);
  const ref=$derived(controlRef(currentRef));
  const trigger=$derived(controlAction(attach));
  const Control=$derived(readControl(type));
  const icon=$derived(icons.get(type));
</script>

{#if Array.isArray(node)}
  {#each keyedChildren(node) as {child,key} (key)}
    <Nodes node={child} {namespace}/>
  {/each}
{:else if typeof node==='number' || typeof node==='string'}{node}
{:else if type===Fragment}
  <Nodes node={props.children} {namespace}/>
{:else if type===shikiOutput}
  <div>{@html node.html}</div>
{:else if Control}
  <Control {...props}/>
{:else if type?.initialize && isSessionHoverSource(props?.src)}
  {#key props.src.read}{#key props.src.path}<SessionInlineImage factory={type} {props} {namespace}/>{/key}{/key}
{:else if type?.initialize}
  {#key type}{#key instanceKey}<Mounted factory={type} {props} {namespace}/>{/key}{/key}
{:else if typeof type==='function'}
  {#key type}{#key instanceKey}<Nodes node={type(props)} {namespace}/>{/key}{/key}
{:else if typeof type==='string'}
  {#if type==='input' && props.type==='checkbox'}
    <input {...native} use:initialCheckboxDefault={props.checked}/>
  {:else if voidTags.has(type)}
    <svelte:element this={type} xmlns={ns} {...native} {...events?.(native)} {@attach ref} {@attach trigger}/>
  {:else}
    <svelte:element this={type} xmlns={ns} {...native} {...events?.(native)} {@attach ref} {@attach trigger}>
      <Nodes node={props.children} namespace={ns}/>
    </svelte:element>
  {/if}
{:else if type===widgetNames.Tooltip}
  <Tooltip {...props}>
    {#snippet children(attachTrigger,triggerEvents)}
      <Nodes node={props.children} attach={attachTrigger} events={triggerEvents} {namespace}/>
    {/snippet}
  </Tooltip>
{:else if type===widgetNames.HoverCard}
  <FileLinkPreview openDelayMs={props.openDelayMs}>
    {#snippet anchor()}<Nodes node={props.anchor} {namespace}/>{/snippet}
    {#snippet content()}<Nodes node={props.content} {namespace}/>{/snippet}
  </FileLinkPreview>
{:else if type===widgetNames.DraggableImage}
  <DraggableImage {...props}/>
{:else if type===widgetNames.ImageLightbox}
  <ImageLightbox {...props}/>
{:else if type===widgetNames.ImagePreview}
  {#if isSessionHoverSource(props.src)}<SessionImagePreview {...props}/>{:else}<ImagePreview {...props}/>{/if}
{:else if type===widgetNames.StateDot}
  <StateDot {...props}/>
{:else if type===widgetNames.JsonBlock}
  {#key instanceKey}<JsonBlock {...props}/>{/key}
{:else if type===widgetNames.DisclosureRow}
  <div class={props.className} data-open={props.open || undefined}>
    {#snippet heading()}
      {#if props.open}<IconChevronUpOutlineRegular className={props.chevronClassName}/>{:else}<Nodes node={props.icon}/>{/if}
      <span>{props.title}</span>
      {#if props.keepContentWhenOpen || !props.open}<Nodes node={props.collapsedContent}/>{/if}
    {/snippet}
    {#if props.expandable}
      <button type="button" data-disclosure-row aria-expanded={props.open} onclick={primaryClick(props.onToggle)}
        onkeydown={event=>{if(event.key==='Enter'||event.key===' '){event.preventDefault();props.onToggle();}}}>
        {@render heading()}
      </button>
    {:else}<div>{@render heading()}</div>{/if}
    {#if props.open}<Nodes node={props.children}/>{/if}
  </div>
{:else if type===widgetNames.FoldToggle}
  <FoldToggle {...props}/>
{:else if icon}
  {@const Icon=icon}
  <Icon {...props}/>
{/if}
