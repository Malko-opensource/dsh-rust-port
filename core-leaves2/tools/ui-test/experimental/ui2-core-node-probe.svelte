<!-- A `conversation.chat.node` occupant for the ui2-core parity tests: the node it received (key, anchor, location
     kind and Turn) and which shared owner props are functions or values (ChatNodeSeat.tsx:138-148). -->
<script>
  let props = $props();
  const facts = $derived(JSON.stringify({
    key:props.node?.key, anchorSeq:props.node?.anchorSeq, location:props.node?.location?.kind,
    turn:props.node?.location?.turn?.turn, status:props.node?.data?.status, cwd:props.cwd,
    owner:Object.fromEntries(['openFile','inspectCall','inspectRequest','forkAt','loadImage','useChat','useTurnData','useDisclosure']
      .map(key => [key, typeof props[key]])),
    tail:typeof props.useTurnData === 'function' ? props.useTurnData('turn-tail') !== undefined : null,
    time:props.node?.data?.time,
    blocks:props.node?.data?.blocks?.map(block => ({kind:block.kind, text:block.text, callId:block.callId, name:block.name,
      argsRaw:block.argsRaw})),
  }));
</script>
<b data-node-probe={props.node?.key} data-facts={facts}></b>
