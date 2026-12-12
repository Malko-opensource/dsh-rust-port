<!-- Port of Body and Content in client-ui-forge/src/client/DiffFile.tsx: host threads on the whole file, the file's lines or
     the note that replaces them with its saved comments (host threads on lines follow when no lines show), then the
     host threads that later commits made outdated, the annotations written on an earlier change, and how many
     annotations the limit leaves out. -->
<script>
  import { IconChevronsUpDownOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { primaryClick } from '../../primitives/control-dom.js';
  import { reviewMatches } from '../../client-modules/packages/experimental/client-ui-forge/src/client/review.js';
  import { groupAnnotations } from './diff-file.js';
  import { fileReview } from './file-review.js';
  import DiffAnnotation from './DiffAnnotation.svelte';
  import DiffLines from './DiffLines.svelte';
  import OutdatedThreads from './OutdatedThreads.svelte';
  import ReviewThread from './ReviewThread.svelte';
  import ThreadCard from './ThreadCard.svelte';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ChangesTab.module.css';
  let { file, large, revealed, text, open, handlers, split, wrap, review, visible, threads, folded, annotations, annotationLimit, t } = $props();
  // React hands each whole-file thread a new `{ kind: 'file' }` place on every render, which the card samples its time on;
  // the port hands a new one whenever any input of the file's body changes, as a render of the original's Body would.
  const filePlace = $derived.by(() => {
    void [file, large, revealed, text, open, handlers, split, wrap, review, visible, threads, folded, annotations, annotationLimit, t];
    return { kind: 'file' };
  });
  const notes = $derived(groupAnnotations(file, annotations, annotationLimit));
  const comments = $derived(fileReview(review, file.path));
  // The binary, oversized and collapsed large file put a note or strip before the same saved comments and host threads,
  // which React keeps mounted from one to another (one position in Content's fragment); one branch keeps them here too.
  const noted = $derived(file.binary || file.oversized || (file.hunks.length !== 0 && large && !revealed));
  // The original's `${source}-${key}` can name two annotations alike (("a-b", "c") and ("a", "b-c")); React draws both
  // with a warning where a keyed each throws, so the pair is encoded unambiguously.
  const annotationKey = item => JSON.stringify([item.source, item.annotation.key]);
</script>
{#snippet records()}{#if review !== undefined}{#each comments.threads as thread (thread.key)}<ReviewThread {thread} actions={review} locked={comments.locked} outdated={!reviewMatches(thread.selection, review.source, file)} {t} />{/each}{/if}{/snippet}
{#snippet lineThreads()}{#if threads !== undefined}{#each threads.lines as item (item.thread.id)}<ThreadCard thread={item.thread} place={item.place} actions={threads.actions} {t} />{/each}{/if}{#each notes.lines as item (annotationKey(item))}<DiffAnnotation path={file.path} {item} {handlers} />{/each}{/snippet}
{#if threads !== undefined}{#each threads.file as thread (thread.id)}<ThreadCard {thread} place={filePlace} actions={threads.actions} {t} />{/each}{/if}{#each notes.file as item (annotationKey(item))}<DiffAnnotation path={file.path} {item} {handlers} />{/each}{#if noted}{#if file.binary || file.oversized}<p class={css.fileNote}>{t(file.binary ? 'diff.binary' : 'diff.fileTooLarge')}</p>{:else}<!-- A large file starts as one collapsed strip, drawn and opened like the collapsed unchanged lines. --><button type="button" class={css.gap} onclick={primaryClick(() => { handlers.reveal(file.path); })}><IconChevronsUpDownOutlineRegular size={12} />{t('diff.largeCollapsed', { count: (file.additions + file.deletions).toLocaleString('en-US') })}</button>{/if}{@render records()}{@render lineThreads()}{:else if file.hunks.length === 0}{@render records()}{@render lineThreads()}{:else}<DiffLines {file} {text} {open} {handlers} {split} {wrap} {review} {visible} {threads} {folded} {t} {comments} annotations={notes.lines} />{/if}{#if threads !== undefined}<OutdatedThreads threads={threads.outdated} actions={threads.actions} {t} />{/if}{#if notes.outdated.length > 0}<div class={css.outdatedAnnotations} data-forge-outdated-annotations=""><div class={css.outdatedAnnotationsTitle}>{t('annotation.outdated', { count: String(notes.outdated.length) })}</div>{#each notes.outdated as item (annotationKey(item))}<DiffAnnotation path={file.path} {item} {handlers} />{/each}</div>{/if}{#if notes.hidden > 0}<p class={css.fileNote} data-forge-hidden-annotations="">{t('annotation.hidden', { count: String(notes.hidden) })}</p>{/if}
