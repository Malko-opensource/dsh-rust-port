<!-- Test tab contents for ReviewDetail: stable snippets taking the frame, as the review page passes them. -->
<script module>
  export { changes, chat };
</script>
{#snippet changes(frame)}<p>{`changes body ${frame.snapshot?.title ?? ''}`}</p>{/snippet}
{#snippet chat(frame)}<p>{`chat body ${frame.snapshot?.title ?? ''}`}</p>{/snippet}
