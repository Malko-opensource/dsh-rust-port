<!-- One keyed portal of client-ui-office-frame-forwarding/src/client/RetainedViews.tsx: renders HeldAttempt into the
     view's stable target, keeps that instance while the key stays (its props follow the view) and while the target is
     the same, and unmounts it when the portal goes, as React's createPortal does. Each portal owns its own mount: a mount
     made by an effect that reruns (one effect for all views) loses its updates once a sibling mount is unmounted
     (svelte 5.60), so the mount here belongs to an effect that only reruns for a new target. -->
<script>
  import { getAllContexts, mount, unmount, untrack } from 'svelte';
  import HeldAttempt from './HeldAttempt.svelte';
  let props = $props();
  const context = getAllContexts();
  const target = $derived(props.view.target);
  $effect(() => {
    const into = target;
    const instance = untrack(() => mount(HeldAttempt, { target: into, props: { get view() { return props.view; } }, context }));
    return () => { void unmount(instance); };
  });
</script>
