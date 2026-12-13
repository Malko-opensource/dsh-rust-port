<script>
  import {untrack} from 'svelte';
  import {codeProgram} from '../client-modules/packages/client/ui-trajectory/src/client/code-program.js';
  import {observeSelectedResult,selectedResultSeq,selectedResultValue,stateOf} from './trajectory-result-controls.js';
  import tableCss from '../ported/packages/client/ui-trajectory/src/client/TrajectoryTable.module.css';
  import ImageGallery from '../attachments/ImageGallery.svelte';

  let {cell, watchToolResult, t, resultImages, loadImage, imageLabels, fileDrag, getTriggerProps} = $props();
  const record = $derived({cell});
  const resultSeq = $derived(selectedResultSeq('output',record));
  let liveResult = $state.raw();
  $effect(() => {
    const seq = resultSeq, factory = watchToolResult;
    return untrack(() => observeSelectedResult(seq,factory,value => {liveResult = value;}));
  });
  const value = $derived(selectedResultValue(liveResult,resultSeq,watchToolResult));
  const running = $derived(stateOf(record) === 'running');
  const program = $derived(codeProgram(cell));
</script>

<div class={tableCss.resultSections}>
  <section class={tableCss.resultSection} aria-label={t('record.rawResult')}>
    <header class={tableCss.overviewHeading}><h3 class={tableCss.resultTitle}>{t('record.rawResult')}</h3></header>
    {#if value === undefined}
      <p class={tableCss.noPayload}>{t(running ? 'code.running' : 'record.rawResultUnavailable')}</p>
    {:else if value !== null && typeof value === 'object'}
      <pre class={tableCss.jsonPayload} aria-label={t('record.resultJson')}>{JSON.stringify(value,null,2)}</pre>
    {:else}
      <pre class={tableCss.programOutput}>{JSON.stringify(value)}</pre>
    {/if}
  </section>
  <section class={tableCss.resultSection} aria-label={t('record.renderedResult')}>
    <header class={tableCss.overviewHeading}><h3 class={tableCss.resultTitle}>{t('record.renderedResult')}</h3></header>
    {#if cell.outputDetail}
      <pre class={[tableCss.programOutput,cell.isError ? tableCss.errorPayload : ''].join(' ')}>{cell.outputDetail}</pre>
    {:else}
      <p class={tableCss.noPayload}>{t(program === undefined ? 'record.noResult' : running ? 'code.running' : 'record.noOutput')}</p>
    {/if}
    {#if loadImage && resultImages.length}
      <ImageGallery images={resultImages} load={loadImage} labels={imageLabels} align="start" {fileDrag} {getTriggerProps}/>
    {/if}
  </section>
</div>
