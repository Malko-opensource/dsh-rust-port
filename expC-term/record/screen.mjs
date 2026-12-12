// Records @xterm/headless 6.0.0 + @xterm/addon-serialize 0.14.0 as terminal-controller drives them: write(string)
// chunks, resize, markers; after each step the active buffer's rows (translateToString false/true), wrap flags,
// cursor, baseY, buffer type, marker lines, and serialize(). Node 24.22.3.
import { createRequire } from 'node:module'
import { readFileSync, writeFileSync, readdirSync } from 'node:fs'
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const req = createRequire(new URL('../../original-841f76d/packages/api/terminal-controller/package.json',import.meta.url))
const { Terminal } = req('@xterm/headless')
const { SerializeAddon } = req('@xterm/addon-serialize')
const STREAMS = FACTORY+'/dsh-rust-port-checks/expC-term/record/streams'

function snapshot(t, s, markers) {
  const b = t.buffer.active
  const rows = []
  for (let i = 0; i < b.length; i++) {
    const line = b.getLine(i)
    rows.push([line.translateToString(false), line.translateToString(true), line.isWrapped])
  }
  return { type: b.type, length: b.length, baseY: b.baseY, viewportY: b.viewportY, cursorX: b.cursorX, cursorY: b.cursorY, rows,
    markers: markers.map(m => [m.line, m.isDisposed]), serialized: s.serialize() }
}

async function run(c) {
  const t = new Terminal({ cols: c.cols, rows: c.rows, scrollback: c.scrollback ?? 1000, allowProposedApi: true })
  const s = new SerializeAddon(); t.loadAddon(s)
  const markers = []
  const steps = []
  for (const op of c.ops) {
    if (op.write !== undefined) await new Promise(r => t.write(op.write, r))
    else if (op.resize) t.resize(op.resize[0], op.resize[1])
    else if (op.mark !== undefined) { const m = t.registerMarker(op.mark); markers.push(m ?? { line: -1, isDisposed: true }) }
    else if (op.disposeMarker !== undefined) markers[op.disposeMarker]?.dispose?.()
    if (op.snap) steps.push(snapshot(t, s, markers))
  }
  steps.push(snapshot(t, s, markers))
  t.dispose()
  return steps
}

const cases = []
const add = (name, cols, rows, ops, scrollback) => cases.push({ name, cols, rows, scrollback, ops: ops.map(op => typeof op === 'string' ? { write: op } : op) })
// --- synthetic, by the required topics ---
add('ascii-wrap', 10, 4, ['0123456789abcdefghij0123\r\n$ '])
add('hangul-wide', 10, 5, ['한국어 출력입니다 그리고 더 긴 문장\r\n', '가나다라마바사아자차카타파하'])
add('cjk-mixed', 12, 5, ['中文字符和English混合输出测试\r\n终端输出\r\n'])
add('wide-last-column', 9, 4, ['12345678가나\r\n', '1234567가\r\n', 'abcdefgh한'])
add('wide-exact-fit', 8, 3, ['가나다라마', '\r\n1234567'])
add('emoji', 12, 4, ['😀 smile 👍🏽 thumbs\r\n🇰🇷🇯🇵 flags\r\n'])
add('emoji-zwj', 16, 4, ['👨‍👩‍👧‍👦 family\r\n👩🏽‍💻 dev 🏳️‍🌈\r\n'])
add('combining', 12, 4, ['é café à́̂\r\n', '한글 NFD 한글\r\n', '́ orphan'])
add('variation-selectors', 12, 3, ['❤️ heart ☺︎ text\r\n'])
add('progress-cr', 30, 4, ['$ make\r\n', 'progress 10%', '\rprogress 55%', '\rprogress 100%\r\n', 'done\r\n$ '])
add('progress-bar', 20, 3, ['[          ] 0%', '\r[=====     ] 50%', '\r[==========] 100%\r\n'])
add('backspace-tab', 20, 3, ['abc\b\bX\tY\tZ\r\n\ttab\b\b!'])
add('cursor-save-restore', 20, 5, ['line1\r\nline2', '\x1b7', '\x1b[4;5Hmoved', '\x1b8', 'back', '\x1b[s\x1b[1;1HTOP\x1b[u!'])
add('cursor-moves', 20, 6, ['\x1b[3;4Hxy\x1b[2Aup\x1b[5Bdn\x1b[10Cfar\x1b[3Dbk\x1b[Gcol1\x1b[2;8fpos\x1b[999;999Hend'])
add('erase', 12, 4, ['aaaaaaaaaa\r\nbbbbbbbbbb\r\ncccccccccc\x1b[2;5H\x1b[K\x1b[1A\x1b[1K\x1b[3;3H\x1b[2K\x1b[4;1Hdddd\x1b[2D\x1b[X\x1b[P\x1b[@Z'])
add('erase-display', 10, 4, ['111111\r\n222222\r\n333333\r\n44\x1b[2;3H\x1b[J', '\x1b[1;1H', 'x\x1b[1J'])
add('alt-screen', 20, 6, ['history 1\r\nhistory 2\r\n', '\x1b[?1049h\x1b[H\x1b[2Jfull screen app\r\nrow 2', { snap: true }, '\x1b[?1049l', 'after'])
add('alt-screen-47', 20, 5, ['main\r\n\x1b[?47hALT\x1b[?47l', '!'])
add('alt-screen-1047', 20, 5, ['main\x1b[?1047hALT\x1b[?1047lZ'])
add('sgr-basic', 30, 4, ['\x1b[1mbold\x1b[22m \x1b[2mdim\x1b[22m \x1b[3mit\x1b[23m \x1b[4mul\x1b[24m \x1b[5mbl\x1b[25m \x1b[7minv\x1b[27m \x1b[8mhid\x1b[28m \x1b[9mst\x1b[29m\r\n'])
add('sgr-colors', 40, 5, ['\x1b[31mred\x1b[32mgreen\x1b[39m \x1b[41mbg\x1b[49m \x1b[91mbright\x1b[101mbg\x1b[0m\r\n', '\x1b[38;5;208m256\x1b[48;5;17mbg\x1b[0m \x1b[38;2;10;20;30mrgb\x1b[48;2;200;100;0mbg\x1b[m\r\n', '\x1b[38:2::1:2:3mcolon\x1b[4:3mcurly\x1b[0m\r\n', '\x1b[1;4;31;42mmulti\x1b[0m plain'])
add('sgr-reset-mid', 20, 3, ['\x1b[1;31mab\x1b[mcd\x1b[0;32mef\x1b[;1mgh'])
add('sgr-bg-erase', 10, 3, ['\x1b[44m\x1b[2J\x1b[Hblue bg\x1b[K\r\n\x1b[0m\x1b[K'])
add('scroll-region', 20, 8, ['1\r\n2\r\n3\r\n4\r\n5\r\n6\r\n7\r\n8', '\x1b[3;6r\x1b[6;1H\nA\nB\nC', { snap: true }, '\x1b[r\x1b[8;1H\r\nX'])
add('scroll-region-reverse', 20, 6, ['a\r\nb\r\nc\r\nd\r\ne\r\nf\x1b[2;5r\x1b[2;1H\x1bM\x1bMtop'])
add('scroll-sequences', 20, 6, ['1\r\n2\r\n3\r\n4\r\n5\r\n6\x1b[2S\x1b[1T\x1b[3;1H\x1b[2L\x1b[1M'])
add('scrollback-trim', 10, 3, [Array.from({ length: 12 }, (_, i) => `row ${i}`).join('\r\n')], 5)
add('scrollback-zero', 10, 3, ['a\r\nb\r\nc\r\nd\r\ne'], 0)
add('long-history', 40, 10, [Array.from({ length: 60 }, (_, i) => `line ${i} ${'한'.repeat(i % 7)}`).join('\r\n')], 30)
add('autowrap-off', 10, 3, ['\x1b[?7l0123456789abcdef\x1b[?7h\r\n0123456789abc'])
add('insert-mode', 12, 3, ['abcdef\x1b[1;3H\x1b[4hXY\x1b[4lZ'])
add('origin-mode', 20, 6, ['\x1b[2;5r\x1b[?6h\x1b[1;1Hin\x1b[?6l\x1b[1;1Hout'])
add('charsets', 20, 3, ['\x1b(0lqqk\x1b(B x\x0e\x1b)0lq\x0fz'])
add('osc-title-link', 30, 3, ['\x1b]0;title\x07\x1b]2;t2\x1b\\\x1b]8;;https://example.invalid\x07link\x1b]8;;\x07 end'])
add('dcs-ignored', 20, 3, ['a\x1bP1$r0m\x1b\\b\x1b[?1h\x1b=c'])
add('newline-modes', 12, 4, ['a\nb\x1b[20hc\nd\x1b[20le\x0bf\x0cg'])
add('tab-stops', 30, 3, ['\x1b[3g\x1b[5G\x1bH\x1b[15G\x1bH\r\ta\tb\tc\x1b[2Z<\x1b[I>'])
add('rep', 20, 3, ['ab\x1b[5bc'])
add('decaln', 6, 3, ['\x1b#8'])
add('ris', 10, 3, ['abc\x1b[31m\x1bcxyz'])
add('wide-overwrite', 10, 3, ['가나다\x1b[1;2HX\x1b[1;5HY'])
add('wide-erase-middle', 10, 3, ['가나다라\x1b[1;3H\x1b[1X'])
add('utf8-replacement', 10, 3, ['a�b\u0000c\u007fd'])
add('controls-c1', 10, 3, ['a\u0085b\u009b31mc\u009b0md'])
// --- resize and reflow ---
add('resize-reflow-narrow', 20, 5, ['0123456789abcdefghij0123456789\r\n한국어 출력입니다 길게\r\n$ ', { resize: [8, 5], snap: true }, { resize: [25, 6], snap: true }, { resize: [3, 4] }])
add('resize-wide-chars', 10, 4, ['가나다라마바사아자차카타\r\n', { resize: [7, 4], snap: true }, { resize: [11, 4] }])
add('resize-rows', 20, 6, ['1\r\n2\r\n3\r\n4\r\n5\r\n6\r\n7\r\n8', { resize: [20, 3], snap: true }, { resize: [20, 10] }])
add('resize-alt', 20, 5, ['main text that wraps around\x1b[?1049hALT', { resize: [10, 3], snap: true }, '\x1b[?1049l', { resize: [30, 5] }])
// --- markers (markScreen) ---
add('marker-follows', 10, 3, ['a\r\nb\r\n', { mark: 0 }, 'c\r\nd\r\ne\r\n', { snap: true }, { mark: -1 }, 'f\r\ng'], 5)
add('marker-trimmed', 10, 3, ['a\r\n', { mark: 0 }, Array.from({ length: 20 }, (_, i) => `x${i}`).join('\r\n')], 4)
add('marker-alt', 10, 3, ['a\r\n', { mark: 0 }, '\x1b[?1049hALT', { snap: true }, { mark: 0 }, '\x1b[?1049lz'])
add('marker-dispose', 10, 3, [{ mark: 0 }, { disposeMarker: 0 }, 'q'])
// --- split writes ---
const chunked = (name, cols, rows, text, sizes) => {
  for (const size of sizes) {
    const ops = []
    for (let i = 0; i < text.length; i += size) ops.push(text.slice(i, i + size))
    add(`${name}/split-${size}`, cols, rows, ops)
  }
}
chunked('split-sgr', 20, 4, '\x1b[1;38;2;1;2;3mX\x1b[0m\x1b[4;5H\x1b]0;t\x07한\r\n', [1, 2, 3, 5])
// --- captured real streams (sanitized), whole and chunked ---
for (const file of readdirSync(STREAMS).filter(f => f.endsWith('.typescript')).sort()) {
  const text = new TextDecoder('utf-8', { ignoreBOM: true }).decode(readFileSync(`${STREAMS}/${file}`))
  const name = file.replace('.typescript', '')
  add(`stream-${name}`, 80, 24, [text])
  chunked(`stream-${name}`, 80, 24, text, [7, 64])
  add(`stream-${name}/narrow`, 33, 9, [text], 50)
}
const out = []
for (const c of cases) out.push({ ...c, steps: await run(c) })
writeFileSync(process.argv[2], JSON.stringify({ node: process.version, xterm: '6.0.0', serialize: '0.14.0', cases: out }))
console.log(process.version, out.length, out.reduce((n, c) => n + c.steps.length, 0))
