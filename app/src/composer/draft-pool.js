// The draft owns uploads until its exact prompt request is accepted by the Host.
import {writable} from 'svelte/store';

const imageTypes = new Set(['image/png', 'image/jpeg', 'image/webp', 'image/gif']);
const defaultConcurrentUploads = 2;

export function createDraftPool({uploads, prompt, cancel}) {
  const drafts = new Map();
  const queue = [];
  let active = 0;
  let disposed = false;

  function pump() {
    while (!disposed && active < defaultConcurrentUploads && queue.length) {
      const job = queue.shift();
      if (job.signal.aborted) continue;
      active++;
      void job.run().finally(() => {
        active--;
        pump();
      });
    }
  }

  function create(sessionId) {
    let state = {text:'', attachments:[], uploads:{}, sending:false, stopping:false, error:''};
    const store = writable(state);
    const inFlight = new Map();
    let attempt;
    let submission;
    let stopping;

    function update(patch) {
      if (disposed) return;
      state = {...state, ...patch};
      store.set(state);
    }

    function setUpload(id, value) {
      update({uploads:{...state.uploads, [id]:value}});
    }

    function start(item) {
      if (disposed) return;
      inFlight.get(item.id)?.abort();
      const abort = new AbortController();
      inFlight.set(item.id, abort);
      const current = () => !abort.signal.aborted && inFlight.get(item.id) === abort;
      setUpload(item.id, {status:'uploading', loaded:0});

      async function run() {
        const name = item.file.name || undefined;
        const onProgress = progress => {
          if (current()) setUpload(item.id, {status:'uploading', ...progress});
        };
        try {
          const service = uploads();
          if (!service) throw new Error('File upload service unavailable');
          const result = item.kind === 'image'
            ? await service.uploadImage(sessionId, item.file, item.file.type, name, abort.signal, onProgress)
            : await service.upload(sessionId, item.file, name, abort.signal, onProgress);
          if (!current()) return;
          if (result.ok) {
            const {receiptId, file} = result.value;
            setUpload(item.id, {status:'ready', receiptId, ...(file === undefined ? {} : {file})});
          } else {
            const error = result.error;
            const refusal = error.code === 'session/attachment-invalid' || error.code === 'subagent/attachment-invalid';
            setUpload(item.id, {status:'error', message:error.message,
              ...(refusal && error.details?.reason !== undefined ? {reason:error.details.reason} : {})});
          }
        } catch (reason) {
          if (current()) setUpload(item.id, {status:'error', message:reason?.message ?? String(reason)});
        } finally {
          if (inFlight.get(item.id) === abort) inFlight.delete(item.id);
        }
      }

      queue.push({signal:abort.signal, run});
      pump();
    }

    function release(item) {
      inFlight.get(item.id)?.abort();
      inFlight.delete(item.id);
      if (item.kind === 'image') URL.revokeObjectURL(item.previewUrl);
    }

    function remove(id) {
      if (state.sending) return;
      const item = state.attachments.find(attachment => attachment.id === id);
      if (!item) return;
      release(item);
      const next = {...state.uploads};
      delete next[id];
      update({attachments:state.attachments.filter(attachment => attachment !== item), uploads:next});
    }

    function add(files) {
      if (disposed || state.sending || !uploads()) return;
      const additions = files.map(file => {
        const id = crypto.randomUUID();
        return imageTypes.has(file.type)
          ? {id, kind:'image', file, previewUrl:URL.createObjectURL(file)}
          : {id, kind:'file', file};
      });
      update({attachments:[...state.attachments, ...additions], error:''});
      for (const item of additions) start(item);
    }

    function retry(id) {
      const item = state.attachments.find(attachment => attachment.id === id);
      const upload = state.uploads[id];
      if (!state.sending && item && upload?.status === 'error' && upload.reason === undefined) start(item);
    }

    async function send(mode) {
      if (disposed || state.sending || state.attachments.some(item => state.uploads[item.id]?.status !== 'ready')) return;
      const text = state.text.trim();
      if (text === '' && state.attachments.length === 0) return;
      const content = state.attachments.map(item => ({type:'file', receiptId:state.uploads[item.id].receiptId}));
      if (text !== '') content.push({type:'text', text});
      const signature = JSON.stringify([mode,content]);
      if (attempt?.signature !== signature) {
        attempt = {signature, requestId:crypto.randomUUID()};
      }
      const clientTimeZone = Intl.DateTimeFormat().resolvedOptions().timeZone;
      const controller = new AbortController();
      submission = controller;
      update({sending:true, error:''});
      try {
        const request = {sessionId, requestId:attempt.requestId, mode, content,
          ...(clientTimeZone ? {clientTimeZone} : {})};
        const result = await prompt(request, controller.signal);
        if (disposed || controller.signal.aborted) return;
        if (!result.ok) {
          update({error:result.error.message});
          return;
        }
        if (result.value?.accepted !== true) throw new TypeError('Host did not return a prompt receipt');
        for (const item of state.attachments) release(item);
        attempt = undefined;
        update({text:'', attachments:[], uploads:{}});
      } catch (reason) {
        if (!disposed && !controller.signal.aborted) update({error:reason?.message ?? String(reason)});
      } finally {
        submission = undefined;
        update({sending:false});
      }
    }

    async function stop() {
      if (disposed || state.stopping) return;
      const controller = new AbortController();
      stopping = controller;
      update({stopping:true, error:''});
      try {
        const result = await cancel({sessionId});
        if (!controller.signal.aborted && !result.ok) update({error:result.error.message});
      } catch (reason) {
        if (!controller.signal.aborted) update({error:reason?.message ?? String(reason)});
      } finally {
        stopping = undefined;
        update({stopping:false});
      }
    }

    return {
      subscribe:store.subscribe,
      setText: text => { if (!state.sending) update({text, error:''}); },
      add, remove, retry, send, stop,
      dispose() {
        submission?.abort();
        stopping?.abort();
        for (const item of state.attachments) release(item);
      },
    };
  }

  return {
    forSession(sessionId) {
      if (!drafts.has(sessionId)) drafts.set(sessionId, create(sessionId));
      return drafts.get(sessionId);
    },
    dispose() {
      disposed = true;
      for (const draft of drafts.values()) draft.dispose();
      queue.length = 0;
      drafts.clear();
    },
  };
}
