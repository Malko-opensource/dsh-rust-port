import { abbreviateHomePath } from "../../../../../../ported/packages/util/workspace-path/src/index.ts";
import { branchLabel } from "../branch-name.js";
export function checkoutLabel(state, home, t) {
    const created = state.worktree.created;
    if (state.worktree.missing !== null && created !== null) {
        const path = abbreviateHomePath(created.path, home);
        return {
            name: created.branch,
            detached: false,
            kind: t('missing.title'),
            tooltip: t('branch.missing', { path }),
            missing: true,
            path: created.path,
            worktree: true,
        };
    }
    if (state.checkout.state !== 'ready')
        return undefined;
    const { root, branch, linked, commit } = state.checkout.checkout;
    const path = abbreviateHomePath(root, home);
    if (created !== null && created.path === root) {
        const base = created.from === null ? created.baseCommit.slice(0, 7) : branchLabel(created.from);
        return {
            name: branch ?? commit,
            detached: branch === null,
            kind: t('checkout.worktreeFrom', { base }),
            tooltip: t('branch.worktree', { base, path }),
            missing: false,
            path: root,
            worktree: true,
        };
    }
    return {
        name: branch ?? commit,
        detached: branch === null,
        kind: t(linked ? 'checkout.worktree' : 'checkout.project'),
        tooltip: t(linked ? 'branch.linked' : 'branch.project', { path }),
        missing: false,
        path: root,
        worktree: linked,
    };
}
