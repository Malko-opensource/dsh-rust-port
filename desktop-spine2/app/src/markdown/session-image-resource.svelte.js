// One native read and object URL per mounted image, with independent lifetimes
// even when an inline image and its hover card refer to the same file.
export function sessionImageResource(source, enabled = () => true) {
  const read = $derived(source().read), path = $derived(source().path), type = $derived(source().type);
  let outcome = $state.raw();
  $effect(() => {
    const owner = read, target = path, mime = type;
    outcome = undefined;
    if (!enabled()) return;
    const abort = new AbortController();
    let url;
    void owner(target,mime,abort.signal).then(blob => {
      if (abort.signal.aborted) return;
      url = URL.createObjectURL(blob);
      outcome = {owner,target,url,blob};
    }).catch(() => {
      if (!abort.signal.aborted) outcome = {owner,target};
    });
    return () => {
      abort.abort();
      if (url !== undefined) URL.revokeObjectURL(url);
    };
  });
  return () => outcome?.owner === read && outcome.target === path ? outcome : undefined;
}
