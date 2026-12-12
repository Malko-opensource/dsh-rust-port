import { LocalAttachmentStore } from '../../original-841f76d/packages/attachment/attachment-local/lib/index.js'
for (const c of [{}, {dshHome: '/h'}, {dshHome: '/h', maxImageBytes: 0}, {dshHome: '/h', imageCompressionConcurrency: 9}, {dshHome: '/h', requestImageByteHeadroom: 0}, {dshHome: '/h', requestImageMinShrinkFactor: 1}, null, [], {dshHome: 1}]) {
  try { console.log(JSON.stringify(c), '=>', JSON.stringify(LocalAttachmentStore.Config(c))) } catch (e) { console.log(JSON.stringify(c), '!!', e.message) }
}
