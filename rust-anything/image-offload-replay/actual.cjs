const { execFileSync } = require('node:child_process');
const { join } = require('node:path');

module.exports.selectImageIndexes = (messageJson, count) => execFileSync(
  join(__dirname, 'actual', 'target', 'debug',
    process.platform === 'win32' ? 'compare-image-offload.exe' : 'compare-image-offload'),
  { input: JSON.stringify([JSON.parse(messageJson), count]), encoding: 'utf8' },
);
