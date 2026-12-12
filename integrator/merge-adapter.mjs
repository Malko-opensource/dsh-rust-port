// Replace or append adapter-map entries by path, editing only those entries' text.
import fs from 'node:fs';
const [mapPath, propPath] = process.argv.slice(2);
let text = fs.readFileSync(mapPath, 'utf8');
const props = JSON.parse(fs.readFileSync(propPath, 'utf8'));
function span(text, at) { // object span containing index `at`, string-aware
  let start = -1, depth = 0, inStr = false;
  for (let i = at; i >= 0; i--) { /* walk back to the opening brace at depth 0 of this entry */ }
  // forward scan from file start to find the object whose range contains `at`
  const stack = [];
  for (let i = 0; i < text.length; i++) {
    const c = text[i];
    if (inStr) { if (c === '\\') i++; else if (c === '"') inStr = false; continue; }
    if (c === '"') inStr = true;
    else if (c === '{') stack.push(i);
    else if (c === '}') { const s = stack.pop(); if (stack.length === 0 && s <= at && i >= at) return [s, i + 1]; }
  }
  throw new Error('no span');
}
const fmt = e => JSON.stringify(e, null, 2).split('\n').map((l, i) => i ? '  ' + l : l).join('\n');
const added = [];
for (const e of props) {
  const key = `"path": ${JSON.stringify(e.path)}`;
  const at = text.indexOf(key);
  if (at < 0) { added.push(e); continue; }
  if (text.indexOf(key, at + 1) >= 0) throw new Error('duplicate ' + e.path);
  const [s, t] = span(text, at);
  text = text.slice(0, s) + fmt(e) + text.slice(t);
}
if (added.length) {
  const end = text.lastIndexOf(']');
  const before = text.slice(0, end).replace(/\s*$/, '');
  text = before + ',\n' + added.map(e => '  ' + fmt(e)).join(',\n') + '\n' + text.slice(end);
}
JSON.parse(text);
fs.writeFileSync(mapPath, text);
console.log('replaced', props.length - added.length, 'added', added.length);
