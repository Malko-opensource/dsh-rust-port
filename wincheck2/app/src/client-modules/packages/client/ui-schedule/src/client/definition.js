export const SCHEDULE_TASK_ID = '@deepseek-ai/dsh-client-ui-schedule/task';
export const SCHEDULE_TASK_KIND = 'scheduleTask';
export function scheduleTaskDefinition(t) {
    return {
        id: SCHEDULE_TASK_ID,
        kind: SCHEDULE_TASK_KIND,
        priority: 'builtin',
        title: () => t('detail.label'),
    };
}
export function scheduleTaskParams(params) {
    if (params === undefined || !('sessionId' in params) || !('id' in params))
        return undefined;
    return { sessionId: params.sessionId, id: params.id };
}
