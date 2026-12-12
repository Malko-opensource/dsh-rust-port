// Record new RegExp(p).test(i) with this Node for a mechanically generated corpus (seeded), plus targeted and long cases.
import { writeFileSync } from 'node:fs'
let seed = 20261211
const rnd = () => { seed = (seed + 0x6D2B79F5) | 0; let t = Math.imul(seed ^ (seed >>> 15), 1 | seed); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296 } // mulberry32
const pick = a => a[Math.floor(rnd() * a.length)]
const lits = ['a', 'b', 'A', 'B', 'k', 'K', '-', '_', ' ', '0', '1', 'é', 'É', 'ſ', 'S', 's', '\u212A', '\n', '{', '}', ']', '\\.', '\\-', '\\/']
const escapes = ['\\d', '\\D', '\\w', '\\W', '\\s', '\\S', '\\x61', '\\x4', '\\u0041', '\\u00e9', '\\u{61}', '\\cJ', '\\c1', '\\c', '\\0', '\\00', '\\012', '\\101', '\\8', '\\9', '\\k', '\\p', '\\t', '\\n', '\\-', '\\a', '\\_']
const classes = ['[ab]', '[^a]', '[a-c]', '[A-Z]', '[\\d-z]', '[\\b]', '[\\w-]', '[]', '[^]', '[a-]', '[-a]', '[\\c1]', '[\\cJ]', '[\\k]', '[\\8]', '[\\101]', '[é-ê]', '[z-a]', '[\\s\\S]', '[^\\W]', '[\\u0041-\\u005a]', '[k]', '[S]']
const assertions = ['^', '$', '\\b', '\\B']
const quants = ['*', '+', '?', '{2}', '{1,}', '{0,2}', '{1,3}', '*?', '+?', '??', '{2,}?', '{0,1}?', '{3,2}', '{', '{,2}', '{2,1x}']
const groupOpen = ['(', '(?:', '(?<n>', '(?<m>', '(?=', '(?!', '(?<=', '(?<!', '(?i:', '(?-i:', '(?m:', '(?s:', '(?i-s:', '(?ms:', '(?ii:', '(?-:', '(?<\\u006e>', '(?<$x>', '(?<1>']
function atom(depth) {
  const r = rnd()
  if (r < 0.35) return pick(lits)
  if (r < 0.5) return pick(escapes)
  if (r < 0.62) return pick(classes)
  if (r < 0.68) return '.'
  if (r < 0.74) return pick(assertions)
  if (r < 0.8) return pick(['\\1', '\\2', '\\k<n>', '\\k<m>', '\\k<x>'])
  if (depth > 0) return pick(groupOpen) + alt(depth - 1) + ')'
  return pick(lits)
}
function term(depth) { const a = atom(depth); return rnd() < 0.3 ? a + pick(quants) : a }
function seq(depth) { let s = ''; const n = 1 + Math.floor(rnd() * 4); for (let i = 0; i < n; i++) s += term(depth); return s }
function alt(depth) { let s = seq(depth); while (rnd() < 0.2) s += '|' + seq(depth); return s }
const inputs = ['', 'a', 'b', 'A', 'B', 'aa', 'ab', 'ba', 'AB', 'aA', 'aaa', 'abab', 'aab', 'abb', 'k', 'K', '\u212A', 's', 'S', 'ſ', 'é', 'É', 'ê', '-', '_', ' ', '0', '01', '1a', 'a\nb', '\n', 'x{', '}', ']', '.', '/', 'ab-AB', 'a_b c', 'AbAb', 'aaaa', 'baab', 'a1b2', '\ta', 'abc', 'zZ', 'a\u2028b', '\u000c', 'aaaaaaaaaaab']
const cases = []
const seen = new Set()
function record(p, ins) { if (seen.has(p)) return; seen.add(p); if (process.env.TRACE) process.stderr.write(JSON.stringify(p) + "\n"); let re; try { re = new RegExp(p) } catch { cases.push([p, null]); return } cases.push([p, ins.map(i => { try { return re.test(i) ? '1' : '0' } catch { return 'E' } }).join('')]) }
// Targeted: direction-sensitive captures, names, modifiers, duplicates, Annex B.
const targeted = [
  '^aa(?<=(a+))\\1$', '^aaa(?<=(a+?))\\1$', '(?<=(a|aa))b', '(?<=(\\w)(\\w))\\2\\1', '(?<=\\1(a))b', '(?<=(a)\\1)b', '(?<=([ab]+))\\1', '(?<=(?<n>a+))\\k<n>$',
  '(?<=a(?=b)b)', '(?<!a(?=b))b', '(?<=^a*)b', '(?<=(?:ab)+)a', '(?<=(a)*)b\\1', '(?<=\\b)a', '(?<=a{2})a', '(?<=a{2,}?)b', '(?<=(?<=a)b)c',
  '(?i:edit)', '(?i:EDIT)', '(?-i:a)', '(?i:a(?-i:b))', '(?i:[a-z]+)', '(?i:\\x61)', '(?i:\\u212a)', '(?i:k)', '(?i:s)', '(?i:é)', '(?i:(a)\\1)', '(a)(?i:\\1)',
  '(?m:^b)', '(?m:a$)', '(?s:a.b)', '(?ms:^.$)', '(?i)', '(?i-i:a)', '(?ii:a)', '(?-:a)', '(?i-:a)', '(?-ims:a)', '(?x:a)', '(?i:a)+', '(?i:a){2}',
  '(?<\\u0061>x)\\k<a>', '(?<\\u{61}>x)\\k<\\u0061>', '(?<a²>x)', '(?<a\\u200c>x)', '(?<a\u200d>x)', '(?<$>x)', '(?<_a1>x)', '(?<1a>x)', '(?<\\ud835\\udc9c>x)', '(?<𝒜>x)', '(?<\\u{1d49c}>x)', '(?<\\ud835>x)', '(?<a\\u{110000}>x)', '(?<>x)', '(?<a>x', '(?<a b>x)', '(?<ª>x)', '(?<·>x)', '(?<a·>x)', '(?<\\x61>x)',
  '(?<n>a)|(?<n>b)', '(?<n>a)(?<n>b)', '((?<n>a)|(?<n>b))(?<n>c)', '(?:(?<n>a)|b)|(?<n>c)', '(?<n>a)|\\k<n>', '\\k<n>|(?<n>a)', '(?:(?<n>a)|(?<n>b))\\k<n>', '(?<n>(?<n>a))', '(?<n>a|(?<n>b))', '(?:(?<n>a)|(?<n>b))+\\k<n>$',
  '\\k<n>', '\\k', '\\k<n', '[\\k]', '(?<n>a)[\\k]', '(?<n>a)\\k', 'a{', 'a{1', 'a{1,', '{1}', 'x{2147483648}', 'x{2147483648,2147483647}', 'x{5,2147483648}',
  '(?=a)*', '(?=a)+b', '(?<=a)*', '(?<=a)?', '(?!a)*b', '\\b*', '^*', '(a*)*b', '(a*)+$', '(a|)*$', '(?:a?)*?b', '(a)|\\1b', '(\\1a)', '(a\\1)', '\\1(a)',
  '[\\d-z]', '[a-\\d]', '[\\w-\\d]', '\\c', '[\\c]', '\\c0', '[\\c_]', '\\u{61}', '\\u00', '\\x', '\\00', '\\08', '\\400', '\\777', '[\\777]', '\\10', '(a)\\10', '(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)\\10',
  // One-byte subjects (every unit <= U+00FF) under a (?i:) modifier: V8 13.6 drops non-Latin-1 atoms and classes.
  '^(?i:Ÿ)$', '^(?i:ÿ)$', '(?i:Ÿ)', '(?i:Μ)', '(?i:μ)', '(?i:µ)', '(?i:[Ÿ])', '(?i:[ŸΜ])', '(?i:[aŸ])', '(?i:[a\\u0100-\\u03ff])', '(?i:[\\u0100-\\u03ff])',
  '(?i:[Ÿ-ſ])', '(?i:[ÿ-Ÿ])', '(?i:[^Ÿ])', '(?i:[^Ÿa])', '(?i:aŸ)', '(?i:Ÿ|ÿ)', '(?i:Ÿ)?b', '^(?i:Ÿ*)$', '(?i:Ÿ+)', '(?<=(?i:Ÿ))b', '(?i:(?=Ÿ))', '(?!(?i:Ÿ))', '^(?!(?i:Ÿ)).', '(?i:\\u0178)', '(?i:(Ÿ))',
  '(Ÿ)(?i:\\1)', '(ÿ)(?i:\\1)', '(?i:(ÿ)\\1)', '(?i:[^\\x00-\\xff])', '(?i:[\\xff-\\u0178])', '(?i:ſ)', '(?i:[ſ])', '(?i:\\u212a)', '(?i:\\u212b)', '(?i:Å)', '(?i:ẞ)', '(?i:ß)',
  // Duplicate names as V8 13.6 admits them: the closing group's own non-participating interval.
  '(?<x>(?<x>a)|b)', '(?<x>a|(?<x>b))', '(?<x>((?<x>a))|b)', '(?:(?<x>(?<x>a))|b)', '(?<x>(?<x>a)b|c)\\k<x>', '^(?<x>(?<x>a)b|c)\\k<x>$', '(?<x>(?<x>a)|b)(?<=\\k<x>)',
  '((?<n>a)|b)(?:c|(?<n>d))', '(?<n>a)|(?:b|(?<n>c))', '(?:(?<n>a)|b)(?<n>c)', '(?<n>a)(?:b|(?<n>c))', '(?:a|(?<n>b))(?<n>c)', '(?<n>a)|(?<n>b)|(?<n>c)', '(?<n>a)|b(?<n>c)|(?<n>d)', '(?:(?<n>a)|(?<n>b)|c)(?<n>d)',
  '(?<n>(?<m>a)|(?<m>b))', '(?<m>a)(?<n>(?<m>b)|c)', '(?<n>x|(?<n>(?<n>a)|b))', '(?<n>(?<n>(?<n>a)|b)|c)', '(?=(?<n>a)|b)(?<n>c)?', '(?<=(?<n>a)|(?<n>b))c', '(?<n>a)\\k<n>|(?<n>b)\\k<n>',
]
for (const p of targeted) record(p, inputs)
const extra = ['aa', 'aaaa', 'aaab', 'ab', 'aab', 'abab', 'cab', 'bc', 'abc', 'EDIT', 'edit', 'Edit', 'xx', 'ABab', 'a\nb', 'aB', 'xa', 'bab',
  'ÿ', 'Ÿ', 'ÿĀ', 'xÿb', 'ÿÿ', 'µ', 'μ', 'Μ', 'µĀ', 'ſ', 's', 'k', 'K', 'å', 'Å', 'ß', 'ẞ', 'ababa', 'cc', 'ac', 'ad', 'bd', 'cd', 'abd',
  'xÿ', 'aÿ', 'ÿa', 'ÿb', 'ÿc', 'é', 'É', 'xé', 'aa', 'ÿÿa', 'A', 'X', 'Y', 'AX', 'ÿÿÿÿ', 'ÿÿÿÿÿ']
for (const p of targeted) { const key = p + '\u0000extra'; if (seen.has(key)) continue; seen.add(key); let re; try { re = new RegExp(p) } catch { continue } cases.push([p, extra.map(i => re.test(i) ? '1' : '0').join(''), 1]) }
while (cases.length < 3200) record(alt(3), inputs)
// Duplicate names: nested and sibling named groups over x/y with alternation, references and lookarounds.
const dupOpen = ['(?<x>', '(?<x>', '(?<y>', '(', '(?:', '(?=', '(?<=', '(?!']
function dupAtom(depth) { const r = rnd(); if (r < 0.3) return pick(['a', 'b', 'c']); if (r < 0.4) return pick(['\\k<x>', '\\k<y>', '\\1', '\\2']); if (depth > 0) return pick(dupOpen) + dupAlt(depth - 1) + ')' + (rnd() < 0.15 ? pick(['?', '*', '{2}']) : ''); return pick(['a', 'b']) }
function dupSeq(depth) { let s = ''; const n = 1 + Math.floor(rnd() * 3); for (let i = 0; i < n; i++) s += dupAtom(depth); return s }
function dupAlt(depth) { let s = dupSeq(depth); while (rnd() < 0.4) s += '|' + dupSeq(depth); return s }
const dupStart = cases.length
while (cases.length < dupStart + 1500) record(dupAlt(3), inputs)
// Disjunctions of more than two alternatives, which V8 rewrites before compiling (consecutive atoms sorted, runs of
// three or more with a common first character factored, runs of single-character atoms merged into one class); the
// rewrite decides what the one-byte filter drops.
function recordExtra(p) { const key = p + '\u0000extra'; if (seen.has(key)) return; seen.add(key); let re; try { re = new RegExp(p) } catch { return } cases.push([p, extra.map(i => re.test(i) ? '1' : '0').join(''), 1]) }
const djTargeted = ['^(?i:a|b|Ÿ)$', '^(?i:a|Ÿ)$', '^(?i:Ā|b|Ÿ)$', '^(?i:Ā|Ž|Ÿ)$', '(?i:xŸ|xa|xb)', '(?i:xŸ|xa)', '(?i:Ÿ|(?:a)|b)', '(?i:Ÿ|[a]|b)',
  '(?i:Ÿ|a*|b)', '(?i:Ÿ|ab|c)', '(?i:Ÿ|a|bc|d)', '(?i:a|Ÿ|bc|d|Ž)', '(?i:Ÿa|Ÿb|Ÿc)', '(?i:aŸ|ab|ac)', '(?i:ÿŸ|ÿa|ÿb)', '(?i:ab|aŸ|a)', '(?i:a|b|Ÿ)+',
  '(?<=(?i:a|b|Ÿ))', '(?i:(a|b|Ÿ))', '(?i:a|b|(?-i:Ÿ))', 'a|b|Ÿ', '(?i:Μ|b|c)', '(?i:µ|Ā|Ž)', '(?i:Ÿ|Ā|a)', '(?i:Ÿ||a|b)', '(?i:\\u0178|a|b)', '(?i:\\x61|Ÿ|b)',
  '(?i:Āa|Āb|Āc|Ÿ|d)', '(?i:ab|Ac|aŸ)', '(?i:ÿa|Ÿb|ÿc)', '(?i:Ÿa|ÿb|Ÿc)', '^(?i:x(?:a|b|Ÿ))$', '(?i:a|b|c)Ÿ', '(?i:(?<=a|b|Ÿ)c)', '(?i:é|Ā|Ÿ)', '(?i:É|Ā|Ÿ)']
// The one-byte filter skips a counted loop's body and stops 100 nodes deep; the analysis folds classes in its walk
// order, which a modifier group's exit and the filter's dropped alternatives change.
djTargeted.push('^(?i:Ÿ){4,}$', '^(?i:Ÿ){4}$', '^(?i:Ÿ)+$', '^(?i:Ÿ)*$', '^(?i:Ÿ){2,3}$', '^(?i:Ÿ|x){5,}$', '^(?i:Ÿ){0,5}$', '^(?i:Ÿ?){5}$',
  '^(?i:(Ÿ))*$', '^(?i:(Ÿ)){2}$', '^' + 'x?'.repeat(120) + '(?i:Ÿ)$', '^' + 'x?'.repeat(30) + '(?i:Ÿ)$', '^(?i:[a]|[x])$', '^(?i:[x]|a)$',
  '^(?i:[a]b|[x]y)$', '^(?i:ſſ|[é])', '^(?i:x|é|ſſ|s)$', '(?i:(?-i:[a]|[x]))', '^(?i:[a]|(?m:[x]))$', '^(?i:[a]|(?-i:x)|[y])$', '^(?i:[a]|[x])+$',
  '^(?i:(?=[a]|[x]))', '^(?i:(?![a]|[x]))', '^(?i:[c]|a|Ÿ)$', '(?i:Ÿ|a|ĀĀ)', '(?i:d|Āa|Āb|Ÿ)', '(?i:a|ÿa|Ÿ)', '(?i:Ÿ|ÿa|a)')
// Wide choices: V8 builds one choice node whatever the number of alternatives, so its filter depth does not grow
// with their count.
for (const n of [10, 50, 97, 98, 99, 100, 110, 200, 400]) {
  djTargeted.push('^(?i:' + 'x+|'.repeat(n) + 'Ÿ)$', '(?i:' + 'x+|'.repeat(n) + 'Ÿ)', '^(?i:' + '[x]y|'.repeat(n) + 'Ÿ)$',
    '^(?i:(?:' + 'x+|'.repeat(n) + 'a)|Ÿ)$', '^x?(?i:' + 'x+|'.repeat(n) + '(?:' + 'y+|'.repeat(n) + 'Ÿ))$')
}
for (const p of djTargeted) recordExtra(p)
const djChars = ['a', 'b', 'x', 'ÿ', 'Ÿ', 'Ā', 'µ', 'Μ', 'ſ', 's', 'é', 'É', 'A']
function djAlt() { const r = rnd(); if (r < 0.08) return ''; if (r < 0.14) return '(?:' + pick(djChars) + ')'; if (r < 0.2) return '[' + pick(djChars) + ']'; if (r < 0.25) return pick(djChars) + '*'; let s = pick(djChars); while (rnd() < 0.35) s += pick(djChars); return s }
const djStart = cases.length
while (cases.length < djStart + 800) { const n = 2 + Math.floor(rnd() * 5); const alts = []; for (let k = 0; k < n; k++) alts.push(djAlt()); const body = alts.join('|'); const wrap = rnd() < 0.8 ? '(?i:' + body + ')' : '(?:' + body + ')'; recordExtra((rnd() < 0.5 ? '^' : '') + (rnd() < 0.2 ? pick(djChars) : '') + wrap + (rnd() < 0.5 ? '$' : '')) }
// Long cases: pattern and input are concatenations of [piece, repeat].
const long = []
import { spawnSync } from 'node:child_process'
// Each long case runs in its own process: V8 13.6 aborts the whole process (out of memory in its RegExp compiler)
// on some deep nestings, which is recorded as 'fatal: <signal or status>'.
const longChild = `const [p, i] = JSON.parse(process.argv[1]); const ps = p.map(([s, n]) => s.repeat(n)).join(''), is = i.map(([s, n]) => s.repeat(n)).join(''); let re, r; try { re = new RegExp(ps) } catch { process.stdout.write('null'); process.exit(0) } try { r = re.test(is) } catch (e) { r = 'exec: ' + e.message.slice(e.message.lastIndexOf(':') + 2) } process.stdout.write(JSON.stringify(r))`
function longCase(p, i) { if (process.env.TRACE) process.stderr.write("long " + JSON.stringify(p) + "\n"); const run = spawnSync(process.execPath, ['-e', longChild, JSON.stringify([p, i])], { encoding: 'utf8', maxBuffer: 1 << 20 }); const r = run.status === 0 ? JSON.parse(run.stdout) : 'fatal: ' + (run.signal ?? 'exit ' + run.status); long.push({ p, i, r }) }
longCase([['a', 20000]], [['a', 20000]])
longCase([['a', 20000]], [['a', 19999], ['b', 1]])
longCase([['(?:a|b)*c', 1]], [['ab', 50000], ['c', 1]])
longCase([['(?:a|b)*c', 1]], [['ab', 2000]])
longCase([['^(a+)+$', 1]], [['a', 100000]])
longCase([['^(?:a|b)*$', 1]], [['ab', 100000]])
longCase([['(?<=a+)b', 1]], [['a', 5000], ['b', 1]])
longCase([['(?<=(a+))b\\1', 1]], [['a', 3000], ['b', 1], ['a', 3000]])
longCase([['^(a)\\1*$', 1]], [['a', 100000]])
longCase([['(?:', 100000], ['a', 1], [')', 100000]], [['a', 1]])
longCase([['(', 30000], ['a', 1], [')', 30000]], [['a', 1]])
longCase([['()', 32767]], [['', 1]])
longCase([['()', 32768]], [['', 1]])
longCase([['(', 32767], [')', 32767]], [['', 1]])
longCase([['(', 32768], [')', 32768]], [['', 1]])
longCase([['(?:', 5000], ['a', 1], [')', 5000]], [['a', 1]])
longCase([['(', 5000], ['a', 1], [')', 5000]], [['a', 1]])
longCase([['(?=', 20000], ['a', 1], [')', 20000]], [['a', 1]])
longCase([['(?<=', 20000], ['a', 1], [')', 20000]], [['a', 1]])
longCase([['a|', 50000], ['b', 1]], [['b', 1]])
longCase([['(?:a*)*', 1], ['b', 1]], [['a', 16], ['c', 1]])
longCase([['a{0,100000}b', 1]], [['a', 100000], ['b', 1]])
longCase([['(?i:', 1], ['A', 10000], [')', 1]], [['a', 10000]])
longCase([['[^b]*b', 1]], [['a', 200000], ['b', 1]])
longCase([['^.*$', 1]], [['x', 200000]])
let pairs = 0
for (const [, r] of cases) if (r !== null) pairs += r.length; else pairs += 1
writeFileSync(process.argv[2], JSON.stringify({ node: process.version, v8: process.versions.v8, inputs, extra, cases, long }))
console.log({ patterns: cases.length, pairs, long: long.length, throws: cases.filter(c => c[1] === null).length })
