// Records the viewer endpoint classification for the Rust port (endpoint_classification.rs).
import { it } from 'vitest'
import { writeFileSync } from 'node:fs'
import { VIEWER_ENDPOINT_CLASSES } from '../../src/endpoint-classification.ts'
import { COMPLETE_VIEWER_ENDPOINT_CLASSES } from '../../src/client/endpoint-classification.ts'
it('record', () => {
  writeFileSync(`${process.env.OUT_DIR!}/viewer_endpoint_classes.json`, JSON.stringify({
    pairs: Object.entries(VIEWER_ENDPOINT_CLASSES),
    complete: Object.keys(COMPLETE_VIEWER_ENDPOINT_CLASSES),
  }))
})
