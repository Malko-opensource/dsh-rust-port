import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
p=f'{FACTORY}/dsh-rust-port-checks/exp-scripts/regexp/gen-corpus.mjs'
s=open(p).read()
def rep(old,new):
    global s
    assert s.count(old)==1,(old[:80],s.count(old))
    s=s.replace(old,new)
rep("""'(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)\\\\10',
]""","""'(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)\\\\10',
  // One-byte subjects (every unit <= U+00FF) under a (?i:) modifier: V8 13.6 drops non-Latin-1 atoms and classes.
  '^(?i:Ÿ)$', '^(?i:ÿ)$', '(?i:Ÿ)', '(?i:Μ)', '(?i:μ)', '(?i:µ)', '(?i:[Ÿ])', '(?i:[ŸΜ])', '(?i:[aŸ])', '(?i:[a\\\\u0100-\\\\u03ff])', '(?i:[\\\\u0100-\\\\u03ff])',
  '(?i:[Ÿ-ſ])', '(?i:[ÿ-Ÿ])', '(?i:[^Ÿ])', '(?i:[^Ÿa])', '(?i:aŸ)', '(?i:Ÿ|ÿ)', '(?i:Ÿ)?b', '^(?i:Ÿ*)$', '(?i:Ÿ+)', '(?<=(?i:Ÿ))b', '(?i:(?=Ÿ))', '(?!(?i:Ÿ))', '^(?!(?i:Ÿ)).', '(?i:\\\\u0178)', '(?i:(Ÿ))',
  '(Ÿ)(?i:\\\\1)', '(ÿ)(?i:\\\\1)', '(?i:(ÿ)\\\\1)', '(?i:[^\\\\x00-\\\\xff])', '(?i:[\\\\xff-\\\\u0178])', '(?i:ſ)', '(?i:[ſ])', '(?i:\\\\u212a)', '(?i:\\\\u212b)', '(?i:Å)', '(?i:ẞ)', '(?i:ß)',
  // Duplicate names as V8 13.6 admits them: the closing group's own non-participating interval.
  '(?<x>(?<x>a)|b)', '(?<x>a|(?<x>b))', '(?<x>((?<x>a))|b)', '(?:(?<x>(?<x>a))|b)', '(?<x>(?<x>a)b|c)\\\\k<x>', '^(?<x>(?<x>a)b|c)\\\\k<x>$', '(?<x>(?<x>a)|b)(?<=\\\\k<x>)',
  '((?<n>a)|b)(?:c|(?<n>d))', '(?<n>a)|(?:b|(?<n>c))', '(?:(?<n>a)|b)(?<n>c)', '(?<n>a)(?:b|(?<n>c))', '(?:a|(?<n>b))(?<n>c)', '(?<n>a)|(?<n>b)|(?<n>c)', '(?<n>a)|b(?<n>c)|(?<n>d)', '(?:(?<n>a)|(?<n>b)|c)(?<n>d)',
  '(?<n>(?<m>a)|(?<m>b))', '(?<m>a)(?<n>(?<m>b)|c)', '(?<n>x|(?<n>(?<n>a)|b))', '(?<n>(?<n>(?<n>a)|b)|c)', '(?=(?<n>a)|b)(?<n>c)?', '(?<=(?<n>a)|(?<n>b))c', '(?<n>a)\\\\k<n>|(?<n>b)\\\\k<n>',
]""")
rep("""const extra = ['aa', 'aaaa', 'aaab', 'ab', 'aab', 'abab', 'cab', 'bc', 'abc', 'EDIT', 'edit', 'Edit', 'xx', 'ABab', 'a\\nb', 'aB', 'xa', 'bab']""",
"""const extra = ['aa', 'aaaa', 'aaab', 'ab', 'aab', 'abab', 'cab', 'bc', 'abc', 'EDIT', 'edit', 'Edit', 'xx', 'ABab', 'a\\nb', 'aB', 'xa', 'bab',
  'ÿ', 'Ÿ', 'ÿĀ', 'xÿb', 'ÿÿ', 'µ', 'μ', 'Μ', 'µĀ', 'ſ', 's', 'k', 'K', 'å', 'Å', 'ß', 'ẞ', 'ababa', 'cc', 'ac', 'ad', 'bd', 'cd', 'abd']""")
rep("""while (cases.length < 3200) record(alt(3), inputs)""","""while (cases.length < 3200) record(alt(3), inputs)
// Duplicate names: nested and sibling named groups over x/y with alternation, references and lookarounds.
const dupOpen = ['(?<x>', '(?<x>', '(?<y>', '(', '(?:', '(?=', '(?<=', '(?!']
function dupAtom(depth) { const r = rnd(); if (r < 0.3) return pick(['a', 'b', 'c']); if (r < 0.4) return pick(['\\\\k<x>', '\\\\k<y>', '\\\\1', '\\\\2']); if (depth > 0) return pick(dupOpen) + dupAlt(depth - 1) + ')' + (rnd() < 0.15 ? pick(['?', '*', '{2}']) : ''); return pick(['a', 'b']) }
function dupSeq(depth) { let s = ''; const n = 1 + Math.floor(rnd() * 3); for (let i = 0; i < n; i++) s += dupAtom(depth); return s }
function dupAlt(depth) { let s = dupSeq(depth); while (rnd() < 0.4) s += '|' + dupSeq(depth); return s }
const dupStart = cases.length
while (cases.length < dupStart + 1500) record(dupAlt(3), inputs)""")
a=s.index('function longCase(p, i) {')
b=s.index('\n',a)
s=s[:a]+"""import { spawnSync } from 'node:child_process'
// Each long case runs in its own process: V8 13.6 aborts the whole process (out of memory in its RegExp compiler)
// on some deep nestings, which is recorded as 'fatal: <signal or status>'.
const longChild = `const [p, i] = JSON.parse(process.argv[1]); const ps = p.map(([s, n]) => s.repeat(n)).join(''), is = i.map(([s, n]) => s.repeat(n)).join(''); let re, r; try { re = new RegExp(ps) } catch { process.stdout.write('null'); process.exit(0) } try { r = re.test(is) } catch (e) { r = 'exec: ' + e.message.slice(e.message.lastIndexOf(':') + 2) } process.stdout.write(JSON.stringify(r))`
function longCase(p, i) { if (process.env.TRACE) process.stderr.write("long " + JSON.stringify(p) + "\\n"); const run = spawnSync(process.execPath, ['-e', longChild, JSON.stringify([p, i])], { encoding: 'utf8', maxBuffer: 1 << 20 }); const r = run.status === 0 ? JSON.parse(run.stdout) : 'fatal: ' + (run.signal ?? 'exit ' + run.status); long.push({ p, i, r }) }"""+s[b:]
open(p,'w').write(s)
