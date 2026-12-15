export function modelDrafts(value) {
    if (!Array.isArray(value))
        return [];
    return value.map(entry => typeof entry === 'object' && entry !== null && !Array.isArray(entry)
        ? entry
        : {});
}

export function modelRowFailures(value) {
    const seen = new Set();
    return modelDrafts(value).map((model) => {
        const failures = new Map();
        const id = model['id'];
        const trimmed = typeof id === 'string' ? id.trim() : '';
        if (trimmed.length === 0)
            failures.set('id', 'modelIdRequired');
        else if (seen.has(trimmed))
            failures.set('id', 'modelIdDuplicate');
        else
            seen.add(trimmed);
        const name = model['name'];
        if (name !== undefined && (typeof name !== 'string' || name.length === 0))
            failures.set('name', 'modelNameInvalid');
        const contextWindow = model['contextWindow'];
        if (contextWindow !== undefined
            && (typeof contextWindow !== 'number' || !Number.isInteger(contextWindow) || contextWindow <= 0)) {
            failures.set('contextWindow', 'modelContextInvalid');
        }
        const maxTokens = model['maxTokens'];
        if (maxTokens !== undefined
            && (typeof maxTokens !== 'number' || !Number.isInteger(maxTokens) || maxTokens <= 0)) {
            failures.set('maxTokens', 'modelMaxTokensInvalid');
        }
        return failures;
    });
}

export function validateDeepSeekModels(value) {
    if (value === undefined)
        return undefined;
    for (const [index, failures] of modelRowFailures(value).entries()) {
        for (const key of failures.values())
            return { index, key };
    }
    return undefined;
}
