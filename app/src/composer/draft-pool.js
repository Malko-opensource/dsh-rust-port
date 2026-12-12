// The draft owns uploads until its exact prompt request is accepted by the Host.
//
// One logical draft per Session id: every pool (the desktop WorkspaceSessions surface, the ui-conversation plugin's
// own Sessions) resolves a Session's draft through one shared table, as the original keeps one input shell per
// Session in its InputHub (ui-conversation input/hub.ts shell()). The first pool to ask creates the draft with its
// services; later pools hold the same draft, and it is disposed when the last pool holding it is disposed. Uploads
// share one concurrency limit.
import {get, writable} from 'svelte/store';

const imageTypes = new Set(['image/png', 'image/jpeg', 'image/webp', 'image/gif']);
const defaultConcurrentUploads = 2;

const uploadQueue = [];
let activeUploads = 0;
function pump() {
  while (activeUploads < defaultConcurrentUploads && uploadQueue.length) {
    const job = uploadQueue.shift();
    if (job.signal.aborted) continue;
    activeUploads++;
    void job.run().finally(() => {
      activeUploads--;
      pump();
    });
  }
}

// Session id -> {draft, holders: Set<pool>}.
const sessionDrafts = new Map();

/**
 * Session ids whose pooled draft holds attachments (input/hub.ts:273 draftHeldSessions: every draft a reference still
 * retains, whether or not a composer currently shows it).
 * @returns the Session ids.
 */
export function draftsHoldingAttachments() {
  return [...sessionDrafts].filter(([, entry]) => get(entry.draft).attachments.length > 0).map(([sessionId]) => sessionId);
}

/** Canonical base64 of one browser image (FileReader data-URL encode, as ui-conversation service.ts:124-137). */
function base64ImageOf(file) {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => {
      const url = String(reader.result);
      resolve(url.slice(url.indexOf(',') + 1));
    };
    reader.onerror = () => reject(reader.error ?? new Error('conversation: image read failed'));
    reader.readAsDataURL(file);
  });
}

/**
 * @param options.ordinary - whether a Session is ordinary (its controller snapshot's `subagent` is null). The Host
 *   stages image uploads for ordinary Sessions only; a subagent continuation's image drafts carry no upload and send
 *   their bytes inline (apply.ts:538-540, service.ts:262-284). Defaults to ordinary.
 */
export function createDraftPool({uploads, prompt, cancel, ordinary = () => true}) {
  const held = new Set();
  const pool = {};

  function create(sessionId) {
    let disposed = false;
    // `failure` is the unresolved prompt (or stop) failure ({error: {code, message, details}}), a new object per
    // failure; it stays until the next submission (or stop) so a remounted composer announces it again.
    // `text` mirrors the Session's editor document (its clipboard text, conversation-session.js); the editor owns the
    // draft's text, references and command claim (input/facade.ts SessionInputShell).
    let state = {text:'', attachments:[], uploads:{}, sending:false, stopping:false, error:'', submission:null, failure:null};
    // The Session's editor: {write(text), frozen()} while a shell owns this draft.
    let editor;
    const store = writable(state);
    const inFlight = new Map();
    let attempt;
    let submission;
    let echoed = [];
    const releaseEchoed = () => { for (const item of echoed) release(item); echoed = []; };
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

      uploadQueue.push({signal:abort.signal, run});
      pump();
    }

    function release(item) {
      inFlight.get(item.id)?.abort();
      inFlight.delete(item.id);
      if (item.kind === 'image') URL.revokeObjectURL(item.previewUrl);
    }

    // Attachments stay as captured while a submission is in flight (the machine's frozen phases refuse admission).
    const frozen = () => state.sending || editor?.frozen() === true;

    function remove(id) {
      if (frozen()) return;
      const item = state.attachments.find(attachment => attachment.id === id);
      if (!item) return;
      release(item);
      const next = {...state.uploads};
      delete next[id];
      update({attachments:state.attachments.filter(attachment => attachment !== item), uploads:next});
    }

    function add(files) {
      if (disposed || frozen() || !uploads()) return;
      const additions = files.map(file => {
        const id = crypto.randomUUID();
        return imageTypes.has(file.type)
          ? {id, kind:'image', file, previewUrl:URL.createObjectURL(file)}
          : {id, kind:'file', file};
      });
      update({attachments:[...state.attachments, ...additions], error:''});
      const stagesImages = ordinary(sessionId);
      for (const item of additions) if (item.kind === 'file' || stagesImages) start(item);
      return additions.map(item => item.id);
    }

    function retry(id) {
      const item = state.attachments.find(attachment => attachment.id === id);
      const upload = state.uploads[id];
      if (!frozen() && item && upload?.status === 'error' && upload.reason === undefined) start(item);
    }

    // One sent attachment as the Host takes it: a staged upload by receipt, an inline image by its bytes.
    async function serializeItem(item) {
      const receiptId = state.uploads[item.id]?.receiptId;
      if (item.kind === 'file' || receiptId !== undefined) return {type:'file', receiptId};
      return imageBytesOf(item);
    }
    async function imageBytesOf(item) {
      const name = item.file.name || undefined;
      return {type:'image', mediaType:item.file.type, data:await base64ImageOf(item.file), ...(name === undefined ? {} : {name})};
    }
    // The Host accepted the prompt: the draft clears; attachments added after it began stay.
    function accept(echo, sent) {
      const gone = new Set(sent);
      const uploadsLeft = Object.fromEntries(Object.entries(state.uploads).filter(([id]) => !sent.some(item => item.id === id)));
      update({text:'', attachments:state.attachments.filter(item => !gone.has(item)), uploads:uploadsLeft,
        submission:{...echo, accepted:true}});
    }
    const disposeListeners = new Set();

    let observeAcceptance;
    // `promptText` (optional) is the serialized prompt text to send in place of the draft text (reference occurrences in
    // their model form, InputHub sinkSerialized); the draft text stays what the user sees.
    // `attachmentIds` (optional) are the attachments captured when the submission began (facade.ts:842 attempt ids).
    // `signal` (optional) is the submission attempt's: once it aborts (the binding ended, facade.ts:842 passes the
    // attempt signal to the sink) nothing more reaches the Host.
    async function send(mode, promptText, attachmentIds, signal) {
      if (signal?.aborted) return {accepted:false};
      const sent = attachmentIds === undefined ? state.attachments : state.attachments.filter(item => attachmentIds.includes(item.id));
      // Every file and every staged image must be ready; an image without an upload sends inline (InputBar.tsx:103-
      // 108).
      // The outcome tells the caller what became of THIS submission ({accepted}, or a refusal with its message): a
      // previous submission's accepted echo never answers for it (service.ts:252-258 reports unfinished uploads).
      if (disposed || state.sending) return {accepted:false};
      if (attachmentIds !== undefined && sent.length !== attachmentIds.length) {
        return {accepted:false, message:'conversation.sendSession: one or more draft attachments are no longer available'};
      }
      if (sent.some(item => (item.kind === 'file' || state.uploads[item.id] !== undefined) && state.uploads[item.id]?.status !== 'ready')) {
        return {accepted:false, message:'conversation.sendSession: one or more files have not finished uploading'};
      }
      const text = (promptText ?? state.text).trim();
      if (text === '' && sent.length === 0) return {accepted:false};
      const signature = JSON.stringify([mode, text, sent.map(item => [item.id, state.uploads[item.id]?.receiptId ?? null])]);
      if (attempt?.signature !== signature) {
        attempt = {signature, requestId:crypto.randomUUID()};
      }
      const clientTimeZone = Intl.DateTimeFormat().resolvedOptions().timeZone;
      const controller = new AbortController();
      submission = controller;
      signal?.addEventListener('abort', () => controller.abort(), {once:true});
      // The submission's echo facts (SessionSnapshot.pendingSubmissions, session.ts:239-256): the shared conversation
      // object turns them into a local echo, published once the Host accepted the prompt.
      const echo = {requestId:attempt.requestId, mode, text, accepted:false, attachments:sent.map(item => item.kind === 'image'
        ? {type:'image', value:{previewUrl:item.previewUrl, ...(item.file.name ? {name:item.file.name} : {})}}
        : {type:'file', value:state.uploads[item.id].file ?? {name:item.file.name}})};
      update({sending:true, error:'', submission:echo, failure:null});
      try {
        const content = await Promise.all(sent.map(serializeItem));
        if (text !== '') content.push({type:'text', text});
        if (disposed || controller.signal.aborted) return {accepted:false};
        const request = {sessionId, requestId:attempt.requestId, mode, content,
          ...(clientTimeZone ? {clientTimeZone} : {})};
        // An Inbox row carrying the request id shows the acceptance before the receipt; a receipt that fails afterwards
        // changes nothing because the Host already holds the message (ui-conversation service.ts:310-313).
        const receipt = prompt(request, controller.signal);
        const observed = new Promise(resolve => { observeAcceptance = id => { if (id === request.requestId) resolve(undefined); }; });
        receipt.catch(() => {});
        const result = await Promise.race([receipt, observed]);
        observeAcceptance = undefined;
        // Once the prompt left, the Host's answer stands even if the attempt was released meanwhile: an accepted message
        // is accepted (the caller clears what no shell commits).
        if (disposed) return {accepted:false};
        if (result === undefined) {
          releaseEchoed();
          echoed = sent;
          attempt = undefined;
          accept(echo, sent);
          return {accepted:true};
        }
        if (!result.ok) {
          if (controller.signal.aborted) return {accepted:false};
          update({error:result.error.message, submission:null, failure:{error:result.error}});
          return {accepted:false, failed:true};
        }
        if (result.value?.accepted !== true) throw new TypeError('Host did not return a prompt receipt');
        // The sent attachments' previews stay alive while the accepted echo may show them; they are released when the
        // next submission begins or the draft is disposed.
        releaseEchoed();
        echoed = sent;
        attempt = undefined;
        accept(echo, sent);
        return {accepted:true};
      } catch (reason) {
        if (!disposed && !controller.signal.aborted) {
          const message = reason?.message ?? String(reason);
          update({error:message, submission:null, failure:{error:{message}}});
        }
        return {accepted:false, failed:true};
      } finally {
        submission = undefined;
        update({sending:false, ...(state.submission?.accepted === true ? {} : {submission:null})});
      }
    }

    async function stop() {
      if (disposed || state.stopping) return;
      const controller = new AbortController();
      stopping = controller;
      update({stopping:true, error:'', failure:null});
      try {
        const result = await cancel({sessionId});
        if (!controller.signal.aborted && !result.ok) update({error:result.error.message, failure:{error:result.error}});
      } catch (reason) {
        const message = reason?.message ?? String(reason);
        if (!controller.signal.aborted) update({error:message, failure:{error:{message}}});
      } finally {
        stopping = undefined;
        update({stopping:false});
      }
    }

    return {
      subscribe:store.subscribe,
      // Returns whether the text was taken: a draft whose submission is in flight keeps its text.
      // Returns whether the text was taken: a draft whose submission is in flight keeps its text. With an editor, the
      // text goes into it (a plain-text replacement, input/facade.ts setDraft).
      setText: text => {
        if (disposed || frozen()) return false;
        if (editor !== undefined) return editor.write(text);
        update({text, error:''});
        return true;
      },
      /** The editor's document text, mirrored (conversation-session.js). */
      mirrorText(text) { if (text !== state.text) update({text}); },
      /** Bind the Session's editor; returns the unbind. */
      bindEditor(binding) {
        editor = binding;
        return () => { if (editor === binding) editor = undefined; };
      },
      add, remove, retry, send, stop,
      /**
       * Accept the in-flight submission with this request id on Inbox evidence (an observed queue row), ahead of its
       * prompt receipt.
       * @param requestId - the observed row's request id.
       */
      observeAcceptance(requestId) { observeAcceptance?.(requestId); },
      /**
       * Take attachments moved from another Session's draft (the original's addAttachments + rebindDraftFiles,
       * apply.ts:378-385): they are appended and staged again for this Session; an image moved to a subagent
       * continuation (`stagesImages` false) keeps its preview and no upload, and sends inline. Refused while a
       * submission is in flight or once disposed.
       * @returns whether the attachments were taken.
       */
      adoptAttachments(items, stagesImages = ordinary(sessionId)) {
        if (disposed || state.sending) return false;
        if (items.length === 0) return true;
        update({attachments:[...state.attachments, ...items], error:''});
        for (const item of items) if (item.kind === 'file' || stagesImages) start(item);
        return true;
      },
      /**
       * Hand attachments over to another draft (the original's removeAttachment after a move, apply.ts:389-391): their
       * uploads here stop, and their previews stay with the receiving draft.
       * @returns whether they were removed.
       */
      detachAttachments(ids) {
        if (disposed || state.sending) return false;
        const moved = new Set(ids);
        const next = {...state.uploads};
        for (const id of moved) {
          inFlight.get(id)?.abort();
          inFlight.delete(id);
          delete next[id];
        }
        update({attachments:state.attachments.filter(item => !moved.has(item.id)), uploads:next});
        return true;
      },
      /**
       * Serialize draft attachments for a command that accepts them (service.ts:484-502 serializeDraftAttachments):
       * every id must still be in the draft and every file uploaded.
       */
      async serializeAttachments(ids) {
        const items = ids.map(id => state.attachments.find(item => item.id === id));
        if (items.some(item => item === undefined)) {
          throw new Error('conversation.serializeDraftAttachments: one or more draft attachments are no longer available');
        }
        if (items.some(item => item.kind === 'file' && state.uploads[item.id]?.status !== 'ready')) {
          throw new Error('conversation.serializeDraftAttachments: one or more files have not finished uploading');
        }
        // service.ts:493-499: a command receives every image as its bytes, a staged one included; files by receipt.
        return Promise.all(items.map(async item => item.kind === 'image' ? imageBytesOf(item)
          : {type:'file', receiptId:state.uploads[item.id].receiptId}));
      },
      /** Drop and release attachments a command consumed (hub.ts:196-199 commandAttachments.release). */
      releaseAttachments(ids) {
        const gone = state.attachments.filter(item => ids.includes(item.id));
        if (gone.length === 0) return;
        for (const item of gone) release(item);
        const next = {...state.uploads};
        for (const item of gone) delete next[item.id];
        update({attachments:state.attachments.filter(item => !gone.includes(item)), uploads:next});
      },
      /** Run once when the draft is disposed (its input machine releases the outstanding attempt). */
      onDispose(listener) {
        disposeListeners.add(listener);
        return () => { disposeListeners.delete(listener); };
      },
      dispose() {
        for (const listener of [...disposeListeners]) listener();
        disposeListeners.clear();
        disposed = true;
        submission?.abort();
        stopping?.abort();
        for (const item of state.attachments) release(item);
        releaseEchoed();
      },
    };
  }

  pool.forSession = sessionId => {
    let entry = sessionDrafts.get(sessionId);
    if (entry === undefined) {
      entry = {draft:create(sessionId), holders:new Set()};
      sessionDrafts.set(sessionId, entry);
    }
    entry.holders.add(pool);
    held.add(sessionId);
    return entry.draft;
  };
  pool.dispose = () => {
    for (const sessionId of held) {
      const entry = sessionDrafts.get(sessionId);
      if (entry === undefined) continue;
      entry.holders.delete(pool);
      if (entry.holders.size === 0) {
        sessionDrafts.delete(sessionId);
        entry.draft.dispose();
      }
    }
    held.clear();
  };
  return pool;
}
