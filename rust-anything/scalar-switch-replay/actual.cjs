const { execFileSync } = require('node:child_process');
const { join } = require('node:path');
const executable = join(__dirname, process.platform === 'win32' ? 'compare.exe' : 'compare');
const call = (name, input) => execFileSync(executable, [name], { input, encoding: 'utf8' });
for (const name of ['fsErrnoCode', 'jsonlErrnoCode', 'sqliteErrnoCode', 'decisionForRank']) {
  exports[name] = value => call(name, String(value));
}
exports.sdkFailureCategory = value => call(
  'sdkFailureCategory',
  Array.from({ length: value.length }, (_, index) => value.charCodeAt(index)).join(' '),
);
