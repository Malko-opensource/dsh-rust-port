<!-- Port of DiffFile (DiffFileSection) in client-ui-forge/src/client/DiffFile.tsx: one file of the changes view, a sticky
     header with the path, badges, line counts, the writes of a local scope, the viewed mark, and file actions, then its
     hunks unified or side by side. Until the section first comes within reach of the scrollport or a thread jump
     targets it, an expanded file that draws lines shows a box of about their height instead. The original's memo
     redraws a section only when its props change; the port's updates follow the props each part reads. -->
<script>
  import { untrack } from 'svelte';
  import Tag from '../../primitives/Tag.svelte';
  import Tooltip from '../../primitives/Tooltip.svelte';
  import FileTypeIcon from '../../primitives/FileTypeIcon.svelte';
  import { primaryClick } from '../../primitives/control-dom.js';
  import { IconCheckCircleOutlineRegular, IconChevronDownOutlineRegular, IconPlusOutlineRegular }
    from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { drawnLines } from '../../client-modules/packages/experimental/client-ui-forge/src/client/diff-rows.js';
  import { restorable } from './restore.js';
  import { drawsLines, WRITE_COPY } from './diff-file.js';
  import { initialChecked } from './field-defaults.js';
  import Counts from './Counts.svelte';
  import DiffBody from './DiffBody.svelte';
  import DiffFileMenu from './DiffFileMenu.svelte';
  import FileLabel from './FileLabel.svelte';
  import FileMarkGlyph from './FileMarkGlyph.svelte';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ChangesTab.module.css';
  const props = $props();
  const file = $derived(props.file);
  const path = $derived(props.file.path);
  const handlers = $derived(props.handlers);
  const reach = $derived(props.handlers.reach);
  const t = $derived(props.t);
  const writing = $derived(props.writing ?? false);
  const name = $derived(path.slice(path.lastIndexOf('/') + 1));
  let element = null;
  let reached = $state(false);
  // A thread jump draws the section for good, so it does not fall back to the box once the jump ends.
  $effect.pre(() => { if (props.drawNow === true) reached = true; });
  const waiting = $derived(props.expanded && !reached && props.drawNow !== true && drawsLines(file, props.large, props.revealed));
  // The observation is released before the effects of the lines that the reach draws, as React runs every effect cleanup
  // of a commit before the effects it mounts, and before a child's own cleanup when the section unmounts.
  let release = null;
  $effect.pre(() => {
    void waiting;
    void reach;
    return () => {
      const done = release;
      release = null;
      done?.();
    };
  });
  $effect(() => {
    /* v8 ignore next -- the section is attached before effects run */
    if (!waiting || element === null) return;
    const sections = reach, shown = element;
    release = untrack(() => sections.observe(shown, () => { reached = true; }));
  });
  // The section element, handed to the view for scrolling; handed again (null, then the element) when the handlers or
  // the path change, as the original's callback ref is.
  const section = (node) => {
    element = node;
    const actions = handlers, at = path;
    untrack(() => { actions.section(at, node); });
    return () => {
      if (element === node) element = null;
      actions.section(at, null);
    };
  };
</script>
{#snippet writeTool(kind)}<Tooltip label={t(WRITE_COPY[kind].tip)} side="bottom" portal delayMs={500}>{#snippet children(attach, events)}<button type="button" class={css.tool} aria-label={t(WRITE_COPY[kind].name, { name })} disabled={writing} data-forge-write={kind} use:attach {...events({ onclick: () => { handlers.write(file, kind); } })}>{#if kind === 'stage'}<IconPlusOutlineRegular />{:else}<FileMarkGlyph mark={kind} />{/if}</button>{/snippet}</Tooltip>{/snippet}
<section {@attach section} class={css.file} data-forge-diff-file={path} data-expanded={props.expanded ? '' : undefined} data-viewed={props.viewed}><div class={css.fileHeader} data-forge-file-writes={props.writes}><button type="button" class={css.fileToggle} aria-expanded={props.expanded} aria-label={t(props.expanded ? 'change.collapse' : 'change.expand', { name })} onclick={primaryClick(() => { handlers.toggle(file); })}><IconChevronDownOutlineRegular size={14} className={css.chevron} /></button><span class={css.fileTitle}><FileTypeIcon {path} size={16} className={css.fileIcon} /><span class={css.filePath}><FileLabel {path} tooltip={props.tooltip} /></span>{#if props.viewed === 'changed'}<Tag tone="warning" className={css.changedTag}><span class={css.changedText}>{t('viewed.changed')}</span></Tag>{/if}{#if props.threads !== undefined && props.threads.unresolved > 0}<Tooltip label={t('thread.next')} side="bottom" delayMs={500}>{#snippet children(attach, events)}<button type="button" class={css.threadCount} aria-label={t('thread.unresolvedAria', { name, count: props.threads.unresolved })} use:attach {...events({ onclick: () => { handlers.nextThread(path); } })}><span class={css.threadCountText}>{t('thread.unresolvedCount', { count: props.threads.unresolved })}</span><span class={css.threadCountNumber}>{props.threads.unresolved}</span></button>{/snippet}</Tooltip>{/if}<span class={css.fileSpacer} data-forge-path-spacer=""></span>{#if props.badge !== ''}<span class={css.badge}>{props.badge}</span>{/if}</span>{#if !file.binary}<Counts {file} {t} />{/if}{#if props.writes !== undefined}<span class={css.fileActions} data-forge-file-actions="">{#if props.writes === 'unstaged' && restorable(file)}{@render writeTool('restore')}{/if}{@render writeTool(props.writes === 'unstaged' ? 'stage' : 'unstage')}</span>{/if}<Tooltip label={props.viewedNote} side="bottom" align="end" portal delayMs={500}>{#snippet children(attach, events)}<label class={css.viewed} data-checked={props.viewed === 'viewed' ? '' : undefined} data-disabled={props.viewedDisabled ? '' : undefined} use:attach {...events({})}><input type="checkbox" checked={props.viewed === 'viewed'} {@attach initialChecked(() => props.viewed === 'viewed')} aria-label={t('viewed.aria', { name })} disabled={props.viewedDisabled} onchange={(event) => {
  // The mark is controlled: it shows the view's state, which the handler changes.
  const next = event.currentTarget.checked;
  event.currentTarget.checked = props.viewed === 'viewed';
  handlers.view(file, next);
}} /><span class={css.viewedMark} aria-hidden="true">{#if props.viewed === 'viewed'}<IconCheckCircleOutlineRegular />{:else}<FileMarkGlyph mark="unviewed" />{/if}</span><span class={css.viewedLabel} aria-hidden="true">{t('viewed.label')}</span></label>{/snippet}</Tooltip>{#if props.visible}<DiffFileMenu {name} {file} {handlers} {t} />{/if}</div>{#if props.expanded}{#if waiting}<div class={css.unreached} style:--forge-rows={drawnLines(file)} data-forge-diff-unreached=""></div>{:else}<DiffBody {...props} />{/if}{/if}</section>
