<script>
  import {untrack} from 'svelte';
  import Nodes from '../markdown/Nodes.svelte';
  let props = $props();
  let image = $state.raw({ status: 'loading' }), attempt = $state(0);
  const setImage = value => { image = value; };
  const setAttempt = update => { attempt = update(attempt); };
  $effect(() => {
    const {attachment, loadImage, load} = props;
    void attempt;
    return untrack(() => load(attachment, loadImage, setImage));
  });
</script>
<Nodes node={props.render(props, image, setImage, setAttempt)} />
