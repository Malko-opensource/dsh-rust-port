<script>
  import {onMount} from 'svelte';

  let {state,respond}=$props();
  let dialog, close, confirm;
  let responding=false;
  async function choose(index) {
    if (responding) return;
    responding=true;
    try { await respond(index); }
    catch(error) { responding=false; console.error('Unable to settle background confirmation',error); }
  }
  function keydown(event) {
    if(event.key==='Escape') {event.preventDefault();void choose(state.cancel);return;}
    if(event.key!=='Tab') return;
    event.preventDefault();
    const active=document.activeElement;
    const next=active===close ? confirm : active===confirm ? close : event.shiftKey ? confirm : close;
    next.focus();
  }
  onMount(()=>{
    document.documentElement.lang=state.copy.id;
    document.title=state.copy.title;
    document.body.classList.add('visible');
    dialog.focus();
    return ()=>document.body.classList.remove('visible');
  });
</script>
<svelte:document onkeydown={keydown}/>
<!-- svelte-ignore a11y_no_noninteractive_element_to_interactive_role (the dedicated shell document contains a single modal dialog) -->
<main bind:this={dialog} role="dialog" tabindex="-1" aria-modal="true" aria-labelledby="title">
  <header>
    <h1 id="title">{state.copy.message}</h1>
    <button type="button" class="close" aria-label={state.copy.close} bind:this={close} onclick={()=>choose(state.cancel)}></button>
  </header>
  <div id="actions"><button type="button" class="primary" bind:this={confirm} onclick={()=>choose(state.accept)}>{state.copy.confirm}</button></div>
</main>
