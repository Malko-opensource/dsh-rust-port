import { Document } from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/yaml@2.9.0/node_modules/yaml/dist/index.js'
const ref = (v) => { const d = new Document({}); d.setIn(['refs', 'K'], v); return d.toString() }
for (const v of ['#\\u', '#a\\u0000b', '\\\\u0001\u0001', '#\\"x', '"\\u2028"']) console.log(JSON.stringify(v), JSON.stringify(ref(v)))
