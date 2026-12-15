// Locations of the factory repositories, derived from this file's own location (no absolute paths).
// The repositories sit side by side under one parent folder, whatever and wherever it is:
//   <parent>/dsh-rust-port          this repository (the product)
//   <parent>/dsh-rust-port-checks   worker check areas, integrator tooling, original-841f76d (the pinned original)
// A worker's copy of this repository inside dsh-rust-port-checks (e.g. dsh-rust-port-checks/expA-liveshare) finds
// the checks repository it sits in when there is no sibling one.
// The paths are real paths (symlinks resolved): vite and vitest resolve module ids to real paths, and the replay
// configs compare those ids against these constants.
import {existsSync,realpathSync} from 'node:fs';
import {dirname,resolve,sep} from 'node:path';
import {fileURLToPath} from 'node:url';

const real=path=>{try{return realpathSync(path);}catch{return path;}};

// No `new URL(..., import.meta.url)` here: under vitest's jsdom environment the global URL is jsdom's, which
// fileURLToPath rejects.
/** This repository's root (the folder holding tools/). */
export const PORT_ROOT=real(resolve(dirname(fileURLToPath(import.meta.url)),'..'));
const sibling=resolve(PORT_ROOT,'..','dsh-rust-port-checks');
const parts=PORT_ROOT.split(sep),inside=parts.lastIndexOf('dsh-rust-port-checks');
/** The checks repository: the sibling folder, or the one this copy sits in. */
export const CHECKS_ROOT=real(existsSync(sibling)||inside<0?sibling:parts.slice(0,inside+1).join(sep));
/** The pinned original install (841f76d), re-cloned into the checks repository. */
export const ORIGINAL_ROOT=real(resolve(CHECKS_ROOT,'original-841f76d'));
/** Optional git checkout of the original repository (all revisions), a further sibling (atlas-bot/reference);
 *  desktop-ipc-contract takes DSH_ORIGINAL_REPO first, and its test skips when the checkout is absent. */
export const ORIGINAL_REPO=resolve(CHECKS_ROOT,'..','atlas-bot','reference','deepseek-harness');
