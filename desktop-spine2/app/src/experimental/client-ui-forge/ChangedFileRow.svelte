<!-- Port of Row (and Rows) in client-ui-forge/src/client/ChangedFiles.tsx: one file or directory of the changed-file tree. -->
<script>
  import clsx from 'clsx';
  import FileTypeIcon from '../../primitives/FileTypeIcon.svelte';
  import MarqueeText from '../../primitives/MarqueeText.svelte';
  import Tooltip from '../../primitives/Tooltip.svelte';
  import { useHoverMarquee } from '../../primitives/marquee.svelte.js';
  import { IconChevronDownOutlineRegular, IconFolderCloseRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import Counts from './Counts.svelte';
  import ChangedFileRow from './ChangedFileRow.svelte';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ChangedFiles.module.css';
  let { node, depth, done, props } = $props();
  const nameRef = { current: null };
  const marquee = useHoverMarquee(nameRef);
  const t = $derived(props.t);
  const directory = $derived(node.kind === 'directory');
  const expanded = $derived(directory && (props.state.query.trim() !== '' || props.state.collapsed[node.path] !== true));
  const threads = $derived(node.kind === 'file' ? props.threadCounts?.get(node.path) ?? 0 : 0);
  const renamed = $derived(node.kind === 'file' && node.file.previousPath !== null
    ? t('diff.renamedPath', { from: node.file.previousPath, path: node.path }) : null);
  const viewed = $derived(done.has(node.path));
  const current = $derived(!directory && props.state.selected === node.path);
  // The row's click goes through the tooltip's events(...) with the others, so the tooltip's own click dismissal runs too.
  const handlers = {
    onpointerenter: marquee.onPointerEnter,
    onpointerleave: marquee.onPointerLeave,
    onclick: (event) => { if (directory) { event.stopPropagation(); props.toggle(node.path); } else props.jump(node.path); },
  };
</script>
{#snippet button(attach, events)}<button type="button" role={props.menu ? 'menuitem' : undefined} class={clsx(css.row, current && css.selected, viewed && css.viewed)} style="padding-inline-start: {8 + depth * 14}px" aria-label={renamed ?? node.path} aria-expanded={directory ? expanded : undefined} aria-description={viewed ? t(directory ? 'viewed.directory' : 'viewed.label') : undefined} data-viewed={viewed ? '' : undefined} aria-current={current ? 'true' : undefined} use:attach {...events(handlers)} onkeydown={(event) => {
  if (!directory || !['ArrowLeft', 'ArrowRight'].includes(event.key)) return;
  event.preventDefault();
  if ((event.key === 'ArrowRight') !== expanded) props.toggle(node.path);
}}><span class={css.chevron} aria-hidden="true">{#if directory}<IconChevronDownOutlineRegular size={12} className={clsx(!expanded && css.collapsed)} />{/if}</span>{#if directory}<IconFolderCloseRegular size={14} />{:else}<FileTypeIcon path={node.path} size={14} />{/if}<MarqueeText ref={nameRef} className={css.name} data-forge-tree-name="">{node.name}</MarqueeText>{#if threads > 0}<Tooltip label={t('thread.treeCount', { count: threads })} portal side="bottom" delayMs={500}>{#snippet children(attachCount, countEvents)}<span class={css.threads} use:attachCount {...countEvents({})}>{threads}</span>{/snippet}</Tooltip>{/if}{#if node.kind === 'file'}<Counts file={node.file} {t} />{/if}</button>{/snippet}
<div>{#if renamed === null}{@render button(() => {}, own => own)}{:else}<Tooltip label={renamed} portal side="left" delayMs={500}>{#snippet children(attach, events)}{@render button(attach, events)}{/snippet}</Tooltip>{/if}{#if node.kind === 'directory' && expanded}{#each node.children as child (`${child.kind}:${child.path}`)}<ChangedFileRow node={child} depth={depth + 1} {done} {props} />{/each}{/if}</div>
