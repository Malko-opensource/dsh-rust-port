const FACTORY=require('node:fs').realpathSync(require('node:path').join(__dirname,'../../..'));  // parent folder of dsh-rust-port and dsh-rust-port-checks
const {execFileSync} = require('node:child_process');
module.exports.nextDelay = (...args) => Number(execFileSync(FACTORY+"/dsh-rust-port-checks/rust-anything/mandatory-policy-replay/actual", args.map(String), {encoding:'utf8'}));
