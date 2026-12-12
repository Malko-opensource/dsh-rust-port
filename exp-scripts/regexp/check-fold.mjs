const canon = new Map()
for (let u = 0; u < 0x10000; u++) { const s = String.fromCharCode(u).toUpperCase(); let c = u; if (s.length === 1) { const cu = s.charCodeAt(0); if (!(u >= 128 && cu < 128)) c = cu } canon.set(u, c) }
const groups = new Map()
for (const [u, c] of canon) { if (!groups.has(c)) groups.set(c, []); groups.get(c).push(u) }
let bad = 0, checked = 0
const esc = u => '\\u' + u.toString(16).padStart(4, '0')
for (let u = 0; u < 0x10000; u++) {
  const re = new RegExp('^(?i:' + esc(u) + ')$')
  const cls = new RegExp('^(?i:[' + esc(u) + '])$')
  const cands = new Set([...groups.get(canon.get(u)), u ^ 0x20, u + 1, u - 1, ...[...String.fromCharCode(u).toLowerCase()].map(c => c.charCodeAt(0)), ...[...String.fromCharCode(u).toUpperCase()].map(c => c.charCodeAt(0))])
  for (const v of cands) {
    if (v < 0 || v > 0xffff) continue
    const want = canon.get(u) === canon.get(v)
    const s = String.fromCharCode(v)
    checked++
    if (re.test(s) !== want || cls.test(s) !== want) { if (bad++ < 20) console.log('mismatch', u.toString(16), v.toString(16), re.test(s), cls.test(s), want) }
  }
}
console.log({ checked, bad })
