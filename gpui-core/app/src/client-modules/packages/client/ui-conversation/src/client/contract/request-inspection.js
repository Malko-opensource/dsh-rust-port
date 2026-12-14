export function inspectRequestPrompt(previous, event, system) {
    const header = event.data.header;
    const rawTools = header.tools;
    const prompt = {
        config: header.config,
        system: system?.text ?? '',
        tools: Array.isArray(rawTools) ? rawTools : [],
        ...(system?.sections === undefined ? {} : { sections: system.sections }),
    };
    if (previous === undefined && event.data.reason !== 'initial')
        return { prompt };
    const systemChanged = previous !== undefined && previous.system !== prompt.system && system?.update !== true;
    const toolsChanged = previous !== undefined
        && JSON.stringify(previous.tools) !== JSON.stringify(prompt.tools);
    if (previous !== undefined && !systemChanged && !toolsChanged)
        return { prompt };
    const origin = system !== undefined && (previous === undefined || systemChanged) ? system : event;
    return {
        prompt,
        change: {
            seq: origin.seq,
            time: origin.time,
            kind: previous === undefined
                ? 'initial'
                : systemChanged && toolsChanged
                    ? 'system-and-tools'
                    : systemChanged ? 'system' : 'tools',
            ...(previous === undefined ? {} : { previous }),
            ...(origin === system && system.rebuilt === true ? { rebuilt: true } : {}),
        },
    };
}
