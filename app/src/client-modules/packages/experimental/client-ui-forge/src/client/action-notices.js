export function actionReporter(notices, nameOf) {
    return (entry, result, keys, params = {}) => {
        const name = nameOf(entry);
        if (result.ok)
            notices.report(keys.done, { tone: 'success', params: { name, ...params } });
        else if (keys.stale !== undefined && result.error.code === 'forgePanel/stale-head')
            notices.report(keys.stale, { params: { name } });
        else if (result.error.code === 'forgePanel/action-unknown')
            notices.report('toast.actionUnknown', { params: { name } });
        else
            notices.report(keys.failed, { params: { message: result.error.message } });
    };
}
