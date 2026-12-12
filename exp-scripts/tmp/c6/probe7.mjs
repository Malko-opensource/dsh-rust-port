import v8 from 'node:v8'
const show = (label, hex) => { try { console.log(label, JSON.stringify(v8.deserialize(Buffer.from(hex, 'hex')))) } catch (e) { console.log(label, 'throws', e.message) } }
show('uint32 wrap', 'ff0f418080808010240000')
const varint = n => { const out = []; do { let b = n % 128; n = Math.floor(n / 128); out.push(n > 0 ? b | 128 : b) } while (n > 0); return Buffer.from(out) }
for (const n of [134217729]) {
  const head = Buffer.concat([Buffer.from([0xff, 0x0f, 0x41]), varint(n)])
  const buf = Buffer.concat([head, Buffer.alloc(n + 8, 0x5f)])
  try { v8.deserialize(buf); console.log(n, 'ok') } catch (e) { console.log(n, 'throws', e.message) }
}
console.log(varint(134217729).toString('hex'))
