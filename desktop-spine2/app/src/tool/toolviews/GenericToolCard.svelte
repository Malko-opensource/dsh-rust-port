<!-- Port of GenericToolCard (packages/client/ui-tool/src/client/tool/toolviews/GenericToolCard.tsx): the fallback row of
     every Tool call no keyed view claims (and of every Auto-denied call), at its current stage. Props: the owner
     payload plus the render site's locale seat `t` and `getFileTriggerProps` (binds the recorded file to the original
     Session). -->
<script module>
  import {
    IconApiOutlineRegular, IconBrowseOutlineRegular, IconCodeOutlineRegular, IconEditOutlineRegular, IconSearchOutlineRegular, IconSparkleRegular,
  } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  /** Variant leading icons (figma table); all glyphs render at 14 inside the 16px leading box. */
  const VARIANT_ICONS = {
    search:IconSearchOutlineRegular, read:IconBrowseOutlineRegular, bash:IconApiOutlineRegular, write:IconEditOutlineRegular,
    edit:IconEditOutlineRegular, code:IconCodeOutlineRegular, others:IconSparkleRegular,
  };
</script>
<script>
  import ToolRow from '../components/ToolRow.svelte';
  import {readCardModel} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/read-card-model.js';
  import {diffCardModel} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/diff-card-model.js';
  import {searchCardModel} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/search-card-model.js';
  import {terminalCardModel, terminalFailed} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/terminal-card-model.js';
  import {webCardModel} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/web-card-model.js';
  import {formatResultImage, toolRowModel} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/tool-call-model.js';
  import {localizeAutoReviewDenial} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/auto-review-denial.js';
  let {toolName, block, cwd, home, openFile, getFileTriggerProps, inspect, useDisclosure, t} = $props();
  const model = $derived(toolRowModel(toolName, block, cwd, home, image => formatResultImage(image, t)));
  const autoReview = $derived(model.autoReviewDenial === null ? null : localizeAutoReviewDenial(model.autoReviewDenial, t));
  const terminal = $derived(terminalCardModel(block, cwd));
  const read = $derived(readCardModel(block, cwd, home));
  const diff = $derived(diffCardModel(block));
  const search = $derived(searchCardModel(block));
  const web = $derived(webCardModel(block));
  // A failing exit status is the terminal card's own error signal (the call itself settles isError:false), surfaced
  // through the row's error summary.
  const state = $derived(model.state === 'ok' && terminal !== null && terminalFailed(terminal) ? 'error' : model.state);
  const singleFile = $derived(model.filePath !== undefined);
  const Icon = $derived(VARIANT_ICONS[model.variant]);
</script>
{#snippet icon()}<Icon size={14} />{/snippet}
<!-- Single-file tools never expose an args body — the path link is the only args interaction. A card is not an args
     body: a read/write/edit row is single-file AND carries a card, so the card expands under the path link. -->
<ToolRow fileContextMenuProps={model.filePath === undefined ? undefined : getFileTriggerProps(model.filePath)} {useDisclosure} {t}
  variant={model.variant} {toolName} {icon} title={t(model.titleKey)} summary={model.summary}
  bodyRaw={singleFile || autoReview !== null ? null : model.bodyRaw} output={autoReview?.output ?? model.output}
  errorSummary={autoReview?.summary ?? model.errorSummary} {terminal} {diff} {read} {search} {web} {state} filePath={model.filePath}
  onOpenFile={singleFile ? openFile : undefined} {inspect} />
