<!-- Port of client-ui-voice-input/src/client/MicrophonePicker.tsx: device selection owns microphone previews while its
     page is active; renders the selected input and previews its measured level without recording audio. -->
<script>
  import { untrack } from 'svelte';
  import { RecordingError } from '../../ported/packages/experimental/client-ui-voice-input/src/client/audio.ts';
  import css from '../../ported/packages/experimental/client-ui-voice-input/src/client/VoiceInput.module.css';
  import { failureText } from '../../client-modules/packages/experimental/client-ui-voice-input/src/client/failure-text.js';
  import InputLevel from './InputLevel.svelte';

  let { useMicrophoneDevice, selectMicrophone, createRecording, t } = $props();
  const selected = $derived(useMicrophoneDevice(value => value));
  let devices = $state.raw(untrack(() => [{ id: selected.id, label: selected.id === '' ? '' : selected.label }]));
  let preview = $state.raw(undefined), error = $state.raw(undefined);
  $effect(() => {
    const selectedId = selected.id, create = createRecording;
    return untrack(() => {
      const media = navigator.mediaDevices;
      const lifetime = new AbortController();
      let capture, enumeration = 0;
      const release = () => {
        if (capture) void capture.dispose().catch(() => undefined);
        capture = undefined;
      };
      preview = undefined; error = undefined;
      const fail = (failure) => {
        if (lifetime.signal.aborted) return;
        error = { failure };
      };
      const acquire = async () => {
        const recording = create();
        capture = recording;
        const interrupted = (failure) => {
          if (capture !== recording || lifetime.signal.aborted) return;
          release(); preview = undefined; fail(failure);
          void refresh();
        };
        try {
          await recording.preview(interrupted);
          if (capture !== recording || lifetime.signal.aborted) return;
          preview = recording; error = undefined;
          void refresh();
        } catch (failure) {
          if (capture !== recording || lifetime.signal.aborted) return;
          release(); preview = undefined; fail(failure);
        }
      };
      const refresh = async () => {
        const request = ++enumeration;
        try {
          if (!media) throw new RecordingError('unavailable');
          const inputs = (await media.enumerateDevices()).filter(device => device.kind === 'audioinput');
          if (lifetime.signal.aborted || request !== enumeration) return;
          // Before permission, browsers may hide device ids and labels; absence then does not establish disconnection.
          const known = inputs.length === 0 || inputs.some(device => device.label !== '');
          const missing = selectedId === '' ? inputs.length === 0 : known && !inputs.some(device => device.deviceId === selectedId);
          const system = inputs.find(device => device.deviceId === 'default');
          const activeDefault = selectedId === '' ? capture?.deviceInfo() : undefined;
          const groupId = activeDefault?.groupId || system?.groupId;
          const physicalDefault = groupId ? inputs.find(device => device.groupId === groupId
            && device.deviceId !== 'default' && device.deviceId !== 'communications') : undefined;
          const defaultLabel = physicalDefault?.label || activeDefault?.label || system?.label || '';
          // Our system row replaces default; communications keeps the OS's separate default communications input.
          const choices = [{ id: '', label: defaultLabel, unavailable: inputs.length === 0 },
            ...inputs.filter(device => device.deviceId !== '' && device.deviceId !== 'default').map(device => ({
              id: device.deviceId, label: device.label,
            }))];
          const previous = devices;
          const next = [...choices];
          if (selectedId !== '' && !next.some(device => device.id === selectedId)) {
            const knownDevice = previous.find(device => device.id === selectedId);
            next.splice(Math.max(1, previous.findIndex(device => device.id === selectedId)), 0,
              { id: selectedId, label: knownDevice?.label ?? '', unavailable: missing });
          }
          devices = next;
          if (missing) { release(); preview = undefined; error = undefined; }
          else if (!document.hidden && !capture) void acquire();
        } catch (failure) { if (request === enumeration) fail(failure); }
      };
      const changed = () => { void refresh(); };
      const hidden = () => {
        if (document.hidden) { release(); preview = undefined; }
        else changed();
      };
      media?.addEventListener('devicechange', changed, { signal: lifetime.signal });
      document.addEventListener('visibilitychange', hidden, { signal: lifetime.signal });
      changed();
      return () => {
        lifetime.abort();
        release();
      };
    });
  });
  const choices = $derived(devices.filter(device => !device.unavailable || device.id === selected.id || device.id === ''));
  const missing = $derived(choices.find(device => device.id === selected.id)?.unavailable);
  const deviceName = (device, index) => {
    if (device.id === '') return device.label ? t('systemMicrophoneNamed', { name: device.label }) : t('systemMicrophone');
    return device.label || (device.id === selected.id ? selected.label : '')
      || (index > 0 ? t('unnamedMicrophone', { number: String(index) }) : t('unnamedSelectedMicrophone'));
  };
</script>
<div class={css.deviceRow} data-voice-input-device="true"><label for="voice-input-device">{t('inputDevice')}</label><span class={css.deviceField}><select id="voice-input-device" value={selected.id} class={preview ? css.deviceSelectMeter : undefined}
  onchange={(event) => {
    const device = choices.find(item => item.id === event.target.value);
    selectMicrophone({ id: device.id, label: device.id === '' ? '' : device.label });
    event.target.value = selected.id;
  }}>{#each choices as device, index (device.id)}<option value={device.id} disabled={device.unavailable}>{deviceName(device, index)}{device.unavailable ? ` — ${t('deviceUnavailable')}` : ''}</option>{/each}</select>{#if preview && !missing}<span class={css.deviceMeter}><InputLevel recording={preview} label={t('inputLevel')} /></span>{/if}</span>{#if error}<span class={css.deviceError} role="alert">{failureText(error.failure, t)}</span>{/if}</div>
