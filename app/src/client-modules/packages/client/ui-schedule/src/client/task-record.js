export function taskNextRunAt(task) {
    return task.deliveryFloorEndsAt !== undefined
        && Date.parse(task.deliveryFloorEndsAt) > Date.parse(task.scheduledAt)
        ? task.deliveryFloorEndsAt : task.scheduledAt;
}
export function taskSessionId(task) {
    return task.target.kind === 'new' ? task.lastDelivery?.targetSessionId : task.target.sessionId;
}
export function ruleFields(rrule) {
    const line = /^RRULE:(.+)$/m.exec(rrule)?.[1] ?? '';
    return new Map(line.split(';').map(field => field.split('=')));
}
export function hostFrequencyKind(task) {
    const anchor = /^DTSTART(?:;TZID=[^:]+)?:\d{8}T\d{4}(\d{2})Z?$/m.exec(task.rrule);
    if (anchor === null)
        return 'custom';
    const fields = ruleFields(task.rrule);
    const freq = fields.get('FREQ');
    if (fields.get('COUNT') === '1' && fields.size === 2 && freq === 'DAILY')
        return 'once';
    if (fields.has('COUNT') || fields.has('UNTIL') || fields.has('BYSECOND'))
        return 'custom';
    const keys = [...fields.keys()];
    const allowed = (names) => keys.every(key => names.includes(key));
    if (freq === 'MINUTELY' && allowed(['FREQ', 'INTERVAL']))
        return 'minutely';
    if (freq === 'HOURLY' && allowed(['FREQ', 'INTERVAL']))
        return 'hourly';
    if (freq === 'DAILY' && anchor[1] === '00'
        && allowed(['FREQ', 'INTERVAL', 'BYHOUR', 'BYMINUTE', 'BYSETPOS'])
        && (!fields.has('BYHOUR') && !fields.has('BYMINUTE') && !fields.has('BYSETPOS')
            || /^\d{1,2}$/.test(fields.get('BYHOUR') ?? '') && /^\d{1,2}$/.test(fields.get('BYMINUTE') ?? '')
                && (!fields.has('BYSETPOS') || fields.get('BYSETPOS') === '1')))
        return 'daily';
    if (freq === 'WEEKLY' && allowed(['FREQ', 'INTERVAL', 'BYDAY'])
        && (fields.get('BYDAY') ?? '').split(',').every(day => /^(MO|TU|WE|TH|FR|SA|SU)$/.test(day)))
        return 'weekly';
    if (freq === 'MONTHLY' && allowed(['FREQ', 'INTERVAL', 'BYMONTHDAY', 'BYSETPOS'])
        && fields.get('BYSETPOS') === '1' && /^\d{1,2},-1$/.test(fields.get('BYMONTHDAY') ?? ''))
        return 'monthly';
    return 'custom';
}
