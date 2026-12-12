import { Document, parseDocument } from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/yaml@2.9.0/node_modules/yaml/dist/index.js'
const ref = (v) => { const d = new Document({}); d.setIn(['version'], 1); d.setIn(['refs', 'K'], v); return d.toString() }
const vals = ['key\n', 'key\n\n', 'key\n\n\n', 'a\n\nb', 'a\nb\n', '\n', '\n\n', '\nx', '  lead\nx', 'a\n  b', 'a \nb', 'a\tb\nc', 'a\r\nb', 'x\n ', 'a\n\nb\n\n', ' \n']
const out = vals.map(v => { const t = ref(v); const back = parseDocument(t).getIn(['refs','K']); return { v, t, ok: back === v } })
console.log(JSON.stringify(out, null, 1))
