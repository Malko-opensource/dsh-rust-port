<!-- Port of packages/client/ui-open-in-app/src/client/OpenInAppAction.tsx: the installed directory catalog adapted to the
     shared opening control; nothing without an eligible application. -->
<script>
  import { APP_LABEL_KEY } from '../../ported/packages/client/ui-open-in-app/src/client/applications.ts';
  import OpenTargetButton from './OpenTargetButton.svelte';

  let props = $props();
  const available = $derived(props.useOpenInAppApps(apps => apps));
  const choice = $derived(props.useOpenInAppChoice(id => id));
  const operation = $derived(props.useOpenInAppLaunch(value => value));
  const shortcut = $derived(props.useShortcuts(rows => rows.find(row => row.id === 'workspace.openLocal')));
  const apps = $derived((available ?? []).flatMap((id) => {
    const key = APP_LABEL_KEY[id];
    return key === undefined ? [] : [{ id, name: props.t(key), icon: props.iconUrl(id) }];
  }));
  const preferred = $derived(apps.find(app => app.id === choice) ?? apps[0]);
  async function execute(gesture) {
    const id = gesture.kind === 'application' ? gesture.id : preferred.id;
    const outcome = await props.launch(id, props.absolutePath);
    if (outcome.kind === 'opened' && gesture.kind === 'application') props.choose(id);
    return outcome;
  }
</script>

{#if preferred !== undefined}{#key props.absolutePath}<OpenTargetButton kind="directory" applications={apps} defaultId={preferred.id} failed={false} t={props.t} busy={operation.phase === 'busy'} {shortcut} report={props.report} {execute} />{/key}{/if}
