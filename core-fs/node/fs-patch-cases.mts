// Records parsePatch/applyHunks results for the fs-patch spec inputs
// (packages/fs/fs-patch/tests/{parse,apply}.spec.ts) plus CR-before-heredoc
// edge cases. Token {{S32000}} stands for 32,000 spaces on both sides.
import { parsePatch, applyHunks, PatchParseError } from '../../original-841f76d/packages/fs/fs-patch/src/index.ts'
import { writeFileSync } from 'node:fs'
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const S = ' '.repeat(32_000)
const expand = (s: string) => s.replaceAll('{{S32000}}', S)
const patch = (...lines: string[]) => ['*** Begin Patch', ...lines, '*** End Patch'].join('\n')
const parses: string[] = [
  patch('*** Add File: dir/a.txt', '+hello', '+', '*** Update File: dir/a.txt', '*** Move to: dir/b.txt', '@@ hello', '-hello', '+hi', '+there', ' same', '-same', '+same', '@@', ' last', '+tail', '*** End of File', '*** Delete File: /tmp/obsolete', '*** Add File: dir/a.txt'),
  patch(), patch('*** Add File: empty'),
  ...['<<EOF', "<<'EOF'", '<<"EOF"'].map(w => `\n${w}\n${patch('*** Add File: $(touch sentinel)', '+`literal` $HOME')}\nEOF\n`),
  `<<EOF\n${patch()}\nanythingEOF`,
  ...['\n', '\r\n', '\r\r\n'].map(nl => patch('*** Add File: a', '+a', '+b').replaceAll('\n', nl)),
  patch('*** Update File: a', '-a\t ', '+b  ', '', ' \t', '@@ anchor  ', '+c'),
  ...['', ' ', '+new', '-old'].map(l => patch('*** Update File: a', l)),
  patch('*** Update File: a', ...['*** Add File: b', '*** Delete File: c', '*** Update File: d', '*** End Patch', '*** Move to: e', '*** End of File', '@@', '*** Environment ID: e'].map(l => ` ${l}`)),
  '\u0085 \n *** Begin Patch \t\n *** Add File: ../a/./文件 \t\n+é e\u0301 \t\n *** End Patch\u0085',
  ...['\u0085', ' ', ' ', '　'].map(sp => `${sp}*** Begin Patch${sp}\n${sp}*** Update File: a${sp}\n*** Move to: b${sp}\n@@ anchor﻿${sp}\n+${sp}🙂﻿${sp}\n*** End Patch${sp}`),
  patch('*** Add File: a', '+{{S32000}}x\t ', '*** Update File: b', '-{{S32000}}x\t ', '+{{S32000}}x\t y'),
  patch('*** Update File: a', '@@', '-a', '+b', '*** End of File', '', ' \t', '@@ next', '+c', '*** End of File', '*** Delete File: b'),
  patch('*** Update File: a', '*** End of File', '+a'),
  '*** Begin Patch\n*** Update File: a\n+x\n \t*** End Patch \t\n', patch('*** End Patch', ' \t'),
  '', ' \t\u0085\n　', 'not a patch', '*** Begin Patch', '*** Begin Patch\n*** Add File: a\n+x', '﻿*** Begin Patch\n*** End Patch',
  '<<EOF\nbad\n*** End Patch\nEOF', '<<EOF\n*** Begin Patch\nbad\nEOF', '<<EOF\n*** Begin Patch\n*** End Patch\nSTOP', '<<EOF\n*** End Patch\nEOF',
  'apply_patch <<EOF\n*** Begin Patch\n*** End Patch\nEOF', '--- a/file\n+++ b/file\n@@ -1 +1 @@\n-a\n+b',
  patch(''), patch('*** Add File: '), patch('*** Unknown: a'), patch('*** Add File: a', 'unprefixed'), patch('*** Delete File: a', '+content'),
  patch('*** Move to: b'), patch('*** Update File: a'), patch('*** Update File: a', '*** Move to: b'), patch('*** Update File: a', '*** Move to: b', '*** Move to: c'),
  patch('*** Update File: a', '@@', '*** Move to: b'), patch('*** Update File: a', 'unprefixed'), patch('*** Update File: a', '@@'), patch('*** Update File: a', '@@', '@@ next'),
  patch('*** Update File: a', '@@', '*** End of File'), patch('*** Update File: a', '@@', '*** Add File: b'), patch('*** Update File: a', '*** Delete File: b'),
  patch('*** Update File: a', '+a', '*** End of File', '+b'), patch('*** End Patch', '+later'), patch('*** Environment ID: env-1'), patch('*** Environment ID:'),
  patch('*** Add File: a', '*** Environment ID: env-1'), patch('*** Update File: a', '+a', '*** Environment ID: env-1'),
  `\n \n<<'EOF'\n${patch('*** Update File: a', '@@')}\nEOF`,
  // CR around the heredoc wrapper (the split removes one CR, the second strip runs after unwrapping).
  '<<EOF\r\n*** Begin Patch\r\n*** Add File: a\r\n+x\r\n*** End Patch\r\nEOF',
  '<<EOF\r\r\n*** Begin Patch\n*** Add File: a\n+x\n*** End Patch\nEOF',
  "<<'EOF'\n*** Begin Patch\r\r\n*** Add File: a\r\r\n+x\r\r\r\n*** End Patch\r\nEOF\r\n",
  '*** Begin Patch\r\r\r\n*** Add File: a\r\r\n+x\r\r\r\n*** End Patch',
  '<<EOF\n*** Begin Patch\n*** Add File: a\n+x\n*** End Patch\nEOF\r',
  '<<EOF\n*** Begin Patch\n*** Add File: a\n+x\n*** End Patch\r\nEOF',
  '\r\n\r\n<<EOF\r\n*** Begin Patch\r\n*** Update File: a\r\n@@\r\n*** End Patch\r\nEOF',
  '*** Begin Patch\r\n*** Update File: a\r\n@@ ctx\r\r\n-a\r\r\n+b\r\n*** End Patch\r',
]
const applies: [string, string[]][] = [
  ['foo\nbar\nbaz\nqux\n', ['@@', ' foo', '-bar', '+BAR', '@@', ' baz', '-qux', '+QUX']],
  ['a\nb\nc\nd\ne\nf\n', ['@@', ' a', '-b', '+B', '@@', ' c', ' d', '-e', '+E', '@@', ' f', '+g', '*** End of File']],
  ['line1\nline2\nline3\n', ['@@', '+after-context', '+second-line', '@@', ' line1', '-line2', '-line3', '+line2-replacement']],
  ['import asyncio  # local import – avoids top‑level dep\n', ['-import asyncio  # local import - avoids top-level dep', '+import asyncio  # HELLO']],
  ['foo\nbar\nbaz\n', ['-foo', '+FOO', ' bar']], ['foo\nbar\nbaz\n', [' foo', ' bar', '-baz', '+BAZ']], ['foo\nbar\nbaz\n', ['+quux', '*** End of File']],
  ['foo\nbar\nbaz\n', ['-bar', '-baz', '+done']], ['foo   \nbar\t\t\n', ['-foo\t', '-bar ', '+done']], ['    foo   \n   bar\t\n', ['- foo', '-bar', '+done']],
  ['x \nx\n', ['-x', '+X']], [' x\nx \n', ['-x', '+X']], ['x–y\n x-y \n', ['-x-y', '+X']], ['x\nx\nx\n', ['-x', '+first', '@@', '-x', '+second']],
  ['fn a\nx\nfn b\nx\n', ['@@ fn b', '-x', '+X']], ['fn\nx\nfn\nx\n', ['@@ fn', '-x', '+first', '@@ fn', '-x', '+second']], ['fn “a”\nx\n', ['@@ fn "a"', '-x', '+X']],
  ['', ['+hello']], ['hello', ['+world']], ['hello\n\n', ['+world']], ['\n', ['+hello']], ['fn\nx\ny\n', ['@@ fn', '+last']], ['x\n', ['+first', '@@', '+second']],
  ['a\nb\nc\n', ['-b']], ['a\n', ['-a']], ['a', ['-a', '+b']], ['x\nx \n', ['-x', '+X', '*** End of File']], ['x\n', ['@@ x', '-x', '+X', '*** End of File']],
  ['x\n', ['-x', '+first', '@@', '-x', '+second', '*** End of File']], ['a\n', ['-a', '+b', '']], ['a\n', ['-a', '-', '+b']], ['', ['-', '+b']], ['a\n', ['@@ a', '-', '+b']],
  ['  context\r\nold\n', [' context', '-old', '+new']], ['a\r\nb\r\n', ['-a', '+A']], ['a\r\n', ['+b']], ['a\rb\n', ['-a\rb', '+c']], ['你好🙂\n', [' 你好🙂', '+é']],
  ['{{S32000}}x–y\n', ['-x-y', '+done']],
  ...[...'‐‑‒–—―−'].map(c => [c, '-']), ...[...'‘’‚‛'].map(c => [c, "'"]), ...[...'“”„‟'].map(c => [c, '"']),
  ...[...'            　'].map(c => [c, ' ']),
].flatMap((entry): [string, string[]][] => typeof entry[1] === 'string' ? [[`a${entry[0]}b\n`, [`-a${entry[1]}b`, '+done']], [`a${entry[1]}b\n`, [`-a${entry[0]}b`, '+done']]] : [entry as [string, string[]]])
applies.push(
  ...['\u0085', ' ', ' ', '　'].map((sp): [string, string[]] => [`${sp}x${sp}\n`, ['-x', '+done']]),
  ['one\n', ['-too', '-many', '-lines']], ['a\n', ['@@ missing', '-a', '+b']], ['fn\na\n', ['@@ fn', '-missing', '+b']], ['fn\na\n', ['-a', '+b', '@@ fn', '+c']],
  ['a\nb\n', ['-b', '+B', '@@', '-a', '+A']], ['a\n', ['-a', '+b', '@@', '-b', '+c']], ['x\ny\n', ['-x', '+X', '*** End of File']], ['a\n', ['-missing', '-', '+b', '+']],
  ['﻿a\n', ['-a', '+b']], ['e\u0301\n', ['-é', '+b']], ['a b\n', ['-a b', '+b']], ['a\rb', ['-a', '-b', '+c']], ['other\n', ['-missing', '+replacement']],
)
const out = { parses: [] as unknown[], applies: [] as unknown[], empty: [] as unknown[] }
for (const input of parses) {
  try { out.parses.push({ input, ok: parsePatch(expand(input)) }) } catch (e) {
    if (!(e instanceof PatchParseError)) throw e
    out.parses.push({ input, error: e.message, lineNumber: e.lineNumber })
  }
}
for (const [before, body] of applies) {
  const [operation] = parsePatch(expand(['*** Begin Patch', '*** Update File: a', ...body, '*** End Patch'].join('\n')))
  out.applies.push({ before, body, result: applyHunks(expand(before), (operation as any).hunks) })
}
for (const before of ['', 'a', 'a\n', 'a\n\n']) out.empty.push({ before, result: applyHunks(before, []) })
writeFileSync(FACTORY+'/dsh-rust-port-checks/core-fs/overlay/fs_patch/cases.json', JSON.stringify(out, null, 1).replaceAll(S, '{{S32000}}') + '\n')
console.log(out.parses.length, out.applies.length, out.empty.length)
