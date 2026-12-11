export function accountClientMetadata(locale, version) {
    if (version === undefined || version === '')
        throw new Error('account: this client build carries no DSH_CLIENT_VERSION');
    return {
        version,
        locale,
        timezoneOffsetSeconds: -new Date().getTimezoneOffset() * 60,
    };
}
