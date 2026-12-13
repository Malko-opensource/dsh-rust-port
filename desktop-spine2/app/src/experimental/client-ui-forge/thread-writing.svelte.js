// Ports of useWriting and useMarkdownLabels in client-ui-forge/src/client/ReviewThreads.tsx.
/**
 * Run one write at a time for a card section, keeping its error until the next attempt.
 * @param t - getter of the forge panel copy, read when a write throws.
 * @returns busy and error getters, and run.
 */
export function createWriting(t) {
  let busy = $state(false);
  let error = $state(null);
  let running = false;
  return {
    get busy() { return busy; },
    get error() { return error; },
    async run(send) {
      if (running) return false;
      running = true;
      busy = true;
      error = null;
      try {
        const failure = await send();
        error = failure ?? null;
        return failure === undefined;
      } catch (_error) {
        error = t()('thread.writeUnknown');
        return false;
      } finally {
        running = false;
        busy = false;
      }
    },
  };
}

/**
 * Build the Markdown chrome copy of comment bodies.
 * @param t - forge panel copy.
 * @returns labels for code fences and footnotes.
 */
export function markdownLabels(t) {
  return {
    code: { copyLabel: t('thread.copy'), copiedLabel: t('thread.copied'),
      toolbarLabels: { codeLabel: t('thread.codeBlock'), wrapLabel: t('thread.wrap'), unwrapLabel: t('thread.unwrap') } },
    footnotes: t('thread.footnotes'),
  };
}
