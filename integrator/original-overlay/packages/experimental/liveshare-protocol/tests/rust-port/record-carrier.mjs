// Records the pinned viewer carrier installer and scripts for the Rust port (viewer_carrier.rs)
// from the built package (package.json main), as the host serves it; vitest would transform it.
// Run: OUT_DIR=<port>/runtime/src/experimental/liveshare_protocol node record-carrier.mjs
import { writeFileSync } from 'node:fs'
import { installViewerCarrier, viewerCarrierScript } from '../../lib/index.js'
const dir = process.env.OUT_DIR
writeFileSync(`${dir}/viewer_carrier_install.js`, installViewerCarrier.toString())
const cases = [
  { basePath: '/r', shareId: '</script><b>', sessionId: 's', readTimeoutMs: 30000 },
  { basePath: '', shareId: 'share 1/x', sessionId: 'fx-alpha', readTimeoutMs: 1.5 },
  { basePath: '/relay', shareId: '', sessionId: '<<', readTimeoutMs: 1e21 },
]
writeFileSync(`${dir}/test_frames/viewer_carrier_scripts.json`, JSON.stringify(cases.map(options => ({ options, script: viewerCarrierScript(options) }))))
