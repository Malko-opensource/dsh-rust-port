const {execFileSync} = require('node:child_process');
module.exports.nextDelay = (...args) => Number(execFileSync("/Volumes/Backup/dsh-rust-port-checks/rust-anything/mandatory-policy-replay/actual", args.map(String), {encoding:'utf8'}));
