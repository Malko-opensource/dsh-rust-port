import { EXPERIMENTAL_BUNDLES } from "../../../../util/official-bundles/src/index.js";
const REGISTRY_COPY = new Map([
    ['registry.npmmirror.com', 'registryNpmmirror'],
]);
const OFFICIAL_NPM_HOST = 'registry.npmjs.org';
export function registryText(registry, t, resolved) {
    const url = registry ?? resolved;
    if (url === null)
        return { name: t('registryDefault'), host: OFFICIAL_NPM_HOST };
    const host = registryHost(url);
    const key = host === OFFICIAL_NPM_HOST ? 'registryOfficial' : REGISTRY_COPY.get(host);
    return { name: key === undefined ? host : t(key), host };
}
function registryHost(registry) {
    try {
        return new URL(registry).host;
    }
    catch {
        return registry;
    }
}
const PLATFORM_KEYS = new Map([
    ['darwin', 'platformDarwin'],
    ['win32', 'platformWin32'],
    ['linux', 'platformLinux'],
    ['wsl', 'platformWsl'],
]);
function platformList(platforms, t) {
    const labels = platforms.map((name) => {
        const key = PLATFORM_KEYS.get(name);
        return key === undefined ? name : t(key);
    });
    if (labels.length === 1)
        return labels.join('');
    return `${labels.slice(0, -1).join(t('platformListSeparator'))}${t('platformListLastSeparator')}${labels.at(-1)}`;
}
const CODE_KEYS = {
    'management-required': 'reasonManagementRequired',
    'unaddressable': 'reasonUnaddressable',
    'unknown-plugin': 'reasonUnknownPlugin',
    'invalid-spec': 'reasonInvalidSpec',
    'already-installed': 'reasonAlreadyInstalled',
    'ambiguous-install': 'reasonAmbiguousInstall',
    'not-bundle': 'reasonNotBundle',
    'not-removable': 'reasonNotRemovable',
    'stop-profile': 'reasonStopProfile',
    'bundle-in-use': 'reasonBundleInUse',
    'stale-approval': 'reasonStaleApproval',
    'incompatible-version': 'reasonIncompatibleVersionUnnamed',
    'unsupported-platform': 'reasonUnsupportedPlatform',
    'unexpected-package': 'reasonUnexpectedPackage',
    'operation-error': 'reasonOperationError',
};
const FAILED_KEYS = {
    enable: 'failedEnable',
    disable: 'failedDisable',
    uninstall: 'failedUninstall',
    rowEnable: 'failedRowEnable',
    rowDisable: 'failedRowDisable',
};
export function managementText(error, t) {
    if (error.code === 'incompatible-version') {
        const named = error.incompatible ?? [];
        const sentences = named.length === 0
            ? [t('reasonIncompatibleVersionUnnamed')]
            : named.map(plugin => t('reasonIncompatibleVersion', {
                plugin: `${plugin.name}@${plugin.version}`, runtime: plugin.runtimeVersion,
                requirements: Object.entries(plugin.requirements).map(([name, range]) => `${name} ${range}`).join(', '),
            }));
        return [...sentences, t(error.installing ? 'reasonIncompatibleInstall' : 'reasonIncompatibleInstalled')].join(t('sentenceSeparator'));
    }
    if (error.code === 'unsupported-platform') {
        const platforms = error.platforms ?? [];
        return platforms.length === 0
            ? t('reasonUnsupportedPlatform')
            : t('reasonUnsupportedPlatformList', { platforms: platformList(platforms, t) });
    }
    if (error.code !== 'operation-error')
        return t(CODE_KEYS[error.code]);
    return error.diagnostic === undefined || error.diagnostic === '' ? t('reasonOperationError') : error.diagnostic;
}
export function shortName(name) {
    const unscoped = name.startsWith('@') ? name.slice(name.indexOf('/') + 1) : name;
    return unscoped.replace(/^dsh-(?:host-|client-)?/, '');
}
export function packageText(pkg, resolveText) {
    return {
        title: pkg.meta?.title === undefined ? pkg.name : resolveText(pkg.meta.title),
        description: pkg.meta?.description === undefined ? undefined : resolveText(pkg.meta.description) || undefined,
        beta: EXPERIMENTAL_BUNDLES.has(pkg.name),
    };
}
export function rowText(row, resolveText) {
    return {
        title: row.meta?.title === undefined ? row.moduleName : resolveText(row.meta.title),
        description: row.meta?.description === undefined ? undefined : resolveText(row.meta.description) || undefined,
    };
}
const RESTART_REASON_KEYS = {
    'no-hmr': 'restartReasonNoHmr',
    'package-moved': 'restartReasonPackageMoved',
    'host-module': 'restartReasonHostModule',
    'unmanaged-plugin': 'restartReasonUnmanagedPlugin',
    'module-comparison': 'restartReasonModuleComparison',
};
export function restartText(key, reason, t) {
    return t(key, { reason: reason === undefined ? '' : t(RESTART_REASON_KEYS[reason]) }).trimEnd();
}
export function noticeText(notice, t) {
    switch (notice.kind) {
        case 'restart': return restartText('restartNotice', notice.reason, t);
        case 'overridden': return t('overriddenNotice', { name: notice.packageName });
        case 'cancelled': return t('installCancelled');
        case 'refresh-failed': return t('refreshError');
        case 'install': return t({
            done: 'installBackgroundDone', failed: 'installBackgroundFailed',
            unconfirmed: 'installBackgroundUnconfirmed', applying: 'installBackgroundApplying', unknown: 'installBackgroundUnknown',
        }[notice.outcome]);
        case 'failed': {
            const reason = notice.error === undefined ? notice.reason : managementText(notice.error, t);
            return t(FAILED_KEYS[notice.action], { reason: reason === '' ? t('reasonOperationError') : reason });
        }
    }
}
