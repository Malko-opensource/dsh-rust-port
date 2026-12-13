<!-- A desktop-style composer surface (OpenedSession.svelte's binding): SessionComposer over the shared object's current
     input shell, followed through its keyboard source. -->
<script>
  import SessionComposer from '../../../app/src/composer/SessionComposer.svelte';
  import {snapshot} from '../../../app/src/sidebar-snapshot.js';
  let {shared} = $props();
</script>
<SessionComposer draft={shared.draft} keyboard={snapshot(shared.keyboardSource)} language="en" running={false} canUpload={false}
  sessionId={shared.sessionId} regions={{attachments:() => {}}} />
