<!-- Port of WorkspacePickerFactory (packages/client/ui-workspace/src/client/WorkspacePicker.tsx:264-313): the
     `workspace.picker` Factory definition — the shared pick flow for another plugin's surface, under the Factory's
     own `workspace.picker.directoryFlow` hole. Caller input {open, anchorRef?, selectedId?, onPick, onClose};
     injected {createWorkspace, useDirectoryFlow}; root hook useWorkspaces; locale seat t ('workspace'). -->
<script>
  import ForwardSlot from '../ForwardSlot.svelte';
  import WorkspacePickFlow from './WorkspacePickFlow.svelte';

  let { t, open, anchorRef, useWorkspaces, createWorkspace, useDirectoryFlow, selectedId, onPick, onClose, renderSlot } = $props();
</script>

{#snippet directoryFlow(owner)}<ForwardSlot request={renderSlot('workspace.picker.directoryFlow', owner)} />{/snippet}
<WorkspacePickFlow {t} {open} {anchorRef} {useWorkspaces} {createWorkspace} {useDirectoryFlow} renderDirectoryFlow={directoryFlow} {selectedId} {onPick} {onClose} />
