import { Document } from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/yaml@2.9.0/node_modules/yaml/dist/index.js'
const ref = (v) => { const d = new Document({}); d.setIn(['refs', 'K'], v); return d.toString() }
for (const v of ['a\x7fb', 'a\x01b', 'a\u0085b', 'a\tb\x01', 'x\r', 'a\x1bb\nc', 'é\x02']) console.log(JSON.stringify(ref(v)))
