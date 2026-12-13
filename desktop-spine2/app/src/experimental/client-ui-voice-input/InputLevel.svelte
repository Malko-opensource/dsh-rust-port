<!-- Port of the InputLevel component in client-ui-voice-input/src/client/MicrophonePicker.tsx: eight-bar meter of the
     previewed microphone level, updated per animation frame without component state. -->
<script>
  import css from '../../ported/packages/experimental/client-ui-voice-input/src/client/VoiceInput.module.css';
  let { recording, label } = $props();
  let meter;
  $effect(() => {
    const source = recording;
    const bars = Array.from(meter.children);
    let frame;
    const draw = () => {
      const decibels = 20 * Math.log10(Math.max(source.amplitude(), 0.00001));
      const count = Math.ceil(Math.max(0, Math.min(1, (decibels + 60) / 60)) * bars.length);
      for (const [index, bar] of bars.entries()) bar.setAttribute('data-active', String(index < count));
      frame = requestAnimationFrame(draw);
    };
    draw();
    return () => { cancelAnimationFrame(frame); };
  });
</script>
<span bind:this={meter} class={css.inputLevel} role="img" aria-label={label}>{#each { length: 8 } as _}<span></span>{/each}</span>
