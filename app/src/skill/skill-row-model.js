/**
 * The view model of packages/client/ui-skill/src/client/SkillRow.tsx (module-private there: firstLine, skillName,
 * resultText, skillRowModel), carried as JS for the Svelte port. Derived from the durable call slice only.
 */

/** First physical line for the collapsed error summary and malformed-args fallback. */
export function firstLine(text) {
  const newline = text.indexOf('\n');
  return newline === -1 ? text : text.slice(0, newline);
}

/** Skill names are the only call argument the compact row presents. */
export function skillName(argsRaw, callId) {
  let parsed;
  try {
    parsed = JSON.parse(argsRaw);
  } catch (_truncatedArgs) {
    // Streaming can expose a truncated JSON prefix; its first line is still
    // more useful than replacing the call with an unrelated catalog lookup.
  }
  if (typeof parsed === 'object' && parsed !== null) {
    const name = parsed.name;
    if (typeof name === 'string' && name !== '') return firstLine(name);
  }
  return argsRaw === '' ? callId : firstLine(argsRaw);
}

/** Flatten durable result blocks under the generic Tool-row text contract.
 *  Keep aligned with ui-tool's models/tool-call-model.ts `resultText`. */
export function resultText(block) {
  if (!('kind' in block)) return null;
  const parts = [];
  for (const item of block.content) {
    parts.push(item.type === 'text' ? item.text : JSON.stringify(item, null, 2));
  }
  if (parts.length === 0 && block.error !== undefined) {
    parts.push(`${block.error.name}: ${block.error.code}`);
  }
  return parts.join('\n') || null;
}

/** Derive display state without consulting the live skill catalog. */
export function skillRowModel(block) {
  const settled = 'kind' in block;
  const argsRaw = (settled ? block.call?.argsRaw : block.argsRaw) ?? '';
  const state = !settled
    ? 'running'
    : block.error?.code === 'interrupted'
      ? 'stopped'
      : block.isError ? 'error' : 'ok';
  const output = resultText(block);
  return {
    name: skillName(argsRaw, block.callId),
    output,
    errorSummary: state === 'error' && output !== null ? firstLine(output) : null,
    state,
  };
}

/** Visually hidden state copy for the color-only running sweep and error tone. */
export function stateStatus(state, t) {
  switch (state) {
    case 'running': return t('row.running');
    case 'error': return t('row.failed');
    default: return null;
  }
}
