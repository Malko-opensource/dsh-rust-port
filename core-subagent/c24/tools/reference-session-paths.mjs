import { evaluateDeclarations } from './reference-declarations.mjs';
import { units } from './language.mjs';

// Evaluate the pinned pure declarations with JS number and UTF-16 semantics.
// Only the existence of an error is compared for inputs outside the domain.
export function sessionPathsReference(adapted) {
  const context = { SessionFormatError: Error };
  const modules = {
    'packages/session/session-format/src/json.ts': ['sessionFormatCount', 'sessionFormatVersion'],
    'packages/session/session-format/src/filename.ts': ['CANONICAL_LOG_FILENAME', 'sessionFormatLogFilename', 'parseSessionFormatLogFilename'],
    'packages/session/session-persistence-jsonl/src/format.ts': ['encodeSegment', 'projectKey']
  };
  evaluateDeclarations(adapted, modules, context);
  const texts = ['', '.', '..', 'session', 'C:\\한글\\😀', '~/🤝', '\uD800', '\uDC12', '-:/\\//', 'a'.repeat(250)+'λ', '_z.3-9'];
  const names = ['session.jsonl','session.v4.jsonl','session.v0.jsonl','session.v01.jsonl','session.v-1.jsonl',
    'session.v9007199254740990.jsonl','session.v9007199254740991.jsonl','session.v9007199254740992.jsonl','session.v9007199254740993.jsonl','session.v'+'9'.repeat(320)+'.jsonl','session.v1.backup.jsonl','session.1.jsonl','session.v4.jsonl.zstd','session.jsonl\n'];
  const numbers = [0, -0, 1, 4, -1, NaN, Infinity, -Infinity, 0.5, Number.MAX_SAFE_INTEGER, Number.MAX_SAFE_INTEGER+1];
  function attempt(fn, value) { try { return fn(value) ?? null; } catch { return null; } }
  const inputs = { texts: texts.map(units), names, numbers: numbers.map(n => {
    const bytes = Buffer.alloc(8); bytes.writeDoubleBE(n); return bytes.toString('hex');
  }) };
  const expected = {
    segments: texts.map(s => attempt(context.encodeSegment,s)),
    projects: texts.map(s => attempt(context.projectKey,s)),
    generations: names.map(s => context.parseSessionFormatLogFilename(s) ?? null),
    names: numbers.map(n => attempt(context.sessionFormatLogFilename,n))
  };
  return { inputs, expected };
}
