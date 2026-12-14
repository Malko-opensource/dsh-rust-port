<script module>
import css from "../ported/packages/client/ui-trajectory/src/client/TrajectoryCell.module.css";
const KIND_LABEL_KEY = {
    system: 'kind.system',
    user: 'kind.user',
    context: 'kind.context',
    compacted: 'kind.compacted',
    message: 'kind.message',
    tool: 'kind.tool',
    subtool: 'kind.sub',
};
const TAG_CLASS = {
    system: css.tagSystem,
    user: css.tagUser,
    context: css.tagContext,
    compacted: css.tagSystem,
    message: css.tagMessage,
    tool: css.tagTool,
    subtool: css.tagSubtool,
};
</script>
<script>
import {formatElapsedSeconds} from "../client-modules/packages/client/ui-trajectory/src/client/trajectory-record.js";
import {controlRef} from "../primitives/control-dom.js";
import {cellAttributes} from "./attributes.js";
let { t, index, kind, text, inputDetail: _inputDetail, promptDetail: _promptDetail, previousPromptDetail: _previousPromptDetail, promptRebuilt: _promptRebuilt, promptMessageDetail: _promptMessageDetail, systemSectionsDetail: _systemSectionsDetail, outputDetail: _outputDetail, resultSeq: _resultSeq, thinkingDetail: _thinkingDetail, sourceBlocks: _sourceBlocks, outputBlocks: _outputBlocks, schemaDetail: _schemaDetail, assistantMetrics: _assistantMetrics, result: _result, callId: _callId, toolName: _toolName, isError: _isError, timeSeconds, startedAt: _startedAt, input, output, think, selected = false, className, ...rest } = $props();
const rootClass = $derived([
        css.root,
        selected ? css.selected : undefined,
        className,
    ].filter((c) => c !== undefined).join(' '));
const showMetrics = $derived(kind === 'message');
</script>
<div class={rootClass} data-kind={kind} data-selected={selected || undefined} {...cellAttributes(rest)} {@attach controlRef(rest.ref)}><span class={css.index}>{"#"}{index}</span><span class={css.tagSlot}><span class={[css.tag, TAG_CLASS[kind]].filter((c) => c !== undefined).join(' ')}>{t(KIND_LABEL_KEY[kind])}</span></span><span class={css.text}>{text}</span><span class={css.trailing}>{#if showMetrics}<span class={css.metric}>{input ?? ''}</span><span class={css.metric}>{output ?? ''}</span><span class={css.metric}>{think ?? ''}</span>{:else}{/if}<span class={css.time}>{formatElapsedSeconds(timeSeconds, t)}</span></span></div>
