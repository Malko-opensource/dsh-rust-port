<!-- Port of client-ui-voice-input/src/client/Waveform.tsx: live microphone amplitude history; animation updates SVG
     geometry without component state churn. Silent audio remains a dotted baseline. -->
<script>
  import css from '../../ported/packages/experimental/client-ui-voice-input/src/client/VoiceInput.module.css';
  let { recording, label } = $props();
  let svg;
  $effect(() => {
    const source = recording;
    const bars = Array.from(svg.querySelectorAll('line')).reverse().map(element => ({ element, level: 0 }));
    let frame, previous = -Infinity;
    const draw = (now) => {
      if (now - previous >= 50) {
        previous = now;
        let next = source?.amplitude() ?? 0;
        for (const bar of bars) {
          const previousLevel = bar.level;
          bar.level = next; next = previousLevel;
          const height = 1 + Math.min(1, bar.level * 5) * 17;
          bar.element.setAttribute('y1', String(20 - height)); bar.element.setAttribute('y2', String(20 + height));
        }
      }
      frame = requestAnimationFrame(draw);
    };
    frame = requestAnimationFrame(draw);
    return () => { cancelAnimationFrame(frame); };
  });
</script>
<svg bind:this={svg} class={css.waveform} viewBox="0 0 640 40" preserveAspectRatio="none" role="img" aria-label={label}>{#each { length: 80 } as _, index}<line x1={index * 8 + 4} x2={index * 8 + 4} y1="19" y2="21" stroke="currentColor" stroke-width="3" stroke-linecap="round" opacity={0.25 + index / 120}></line>{/each}</svg>
