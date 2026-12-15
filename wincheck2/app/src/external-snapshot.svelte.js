import {onDestroy,untrack} from 'svelte';

// A cell belongs to one mounted source call. Reading a snapshot describes the
// render; only committing that render may install or replace the listener.
export function externalSnapshot(){
  let revision=$state(0);
  let active,committed;
  function stop(){
    const previous=active;
    active=undefined;
    previous?.release?.();
  }
  function changed(){
    const {value,snapshot}=committed;
    try{return !Object.is(value,snapshot());}
    catch{return true;} // Re-read in the renderer so its error boundary owns the error.
  }
  function commit(frame){
    committed=frame;
    if(!active){
      const subscribe=frame.subscribe,token={subscribe};
      active=token;
      const notify=()=>untrack(()=>{if(active===token&&changed())revision++;});
      try{
        const release=subscribe(notify);
        if(active===token)token.release=release;
        else release();
      }catch(error){if(active===token)active=undefined;throw error;}
    }
    // Covers a mutation after render and before subscribing, even when the
    // source does not notify a newly installed listener.
    if(changed())revision++;
  }
  const cell={commit,prepare(subscribe){if(active&&active.subscribe!==subscribe)stop();},
    stop(){committed=undefined;stop();},read(queue,subscribe,snapshot,serverSnapshot){
    if(queue===null){
      if(!serverSnapshot)throw Error('Missing getServerSnapshot, which is required for server-rendered content. Will revert to client rendering.');
      return serverSnapshot();
    }
    void revision;
    const value=untrack(snapshot);
    queue.push({cell,subscribe,snapshot,value});
    return value;
  }};
  return cell;
}

export function renderSubscriptions(render){
  const owned=new Set();
  function releaseAll(){
    const errors=[];
    for(const cell of owned){try{cell.stop();}catch(error){errors.push(error);}}
    owned.clear();
    if(errors.length)throw errors[0];
  }
  const frame=$derived.by(()=>{
    const queue=$effect.tracking()?[]:null;
    return {value:render(queue),queue};
  });
  $effect(()=>{
    const {queue}=frame;
    untrack(()=>{
      try{
        const next=new Set(queue.map(f=>f.cell));
        for(const cell of owned)if(!next.has(cell)){owned.delete(cell);cell.stop();}
        for(const f of queue)f.cell.prepare(f.subscribe);
        for(const f of queue){owned.add(f.cell);f.cell.commit(f);}
      }catch(error){
        try{releaseAll();}catch(cleanup){throw new AggregateError([error,cleanup]);}
        throw error;
      }
    });
  });
  onDestroy(releaseAll);
  return ()=>frame.value;
}
