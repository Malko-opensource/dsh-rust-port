export async function removeProviderProfile(operations, controller, target) {
    if (target.credentialRef !== undefined) {
        const credential = await operations.removeCredential(target.credentialRef);
        if (credential !== undefined)
            return credential;
    }
    const written = await operations.writeSettings(target.settingsNs, [{ op: 'unset', path: [...target.settingsPath] }], undefined);
    if (written.kind !== 'written')
        return written.message;
    await controller.load();
    return undefined;
}

export function needsSetup(row, anyUsable) {
    if (anyUsable || row.entry.provider === 'deepseek-account')
        return false;
    if (row.entry.settingsPath.length > 0 || row.adapterNs !== row.entry.settingsNs)
        return false;
    return row.credential?.configured !== true;
}

export function providerTargetLabel(target) {
    return target.provider === target.displayName
        ? target.provider
        : `${target.displayName} (${target.provider})`;
}

export function providerCopy(template, target) {
    return template.replace('{provider}', () => providerTargetLabel(target));
}
