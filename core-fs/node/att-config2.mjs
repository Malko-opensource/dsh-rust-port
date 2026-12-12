import { LocalAttachmentStore } from '../../original-841f76d/packages/attachment/attachment-local/lib/index.js'
for (const c of [{maxImageBytes: 1.5}, {maxImageBytes: '5'}, {imageCompressionConcurrency: 0}, {requestImageByteHeadroom: 1.5}, {maxImageBytes: 0, imageCompressionConcurrency: 9}]) {
  try { console.log(JSON.stringify(c), '=>', JSON.stringify(LocalAttachmentStore.Config(c))) } catch (e) { console.log(JSON.stringify(c), '!!', e.message) }
}
