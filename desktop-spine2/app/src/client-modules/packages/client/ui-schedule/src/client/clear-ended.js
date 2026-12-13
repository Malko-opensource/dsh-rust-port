export function createClearEnded(deps) {
    return async () => {
        let result;
        try {
            result = await deps.removeInactive();
        }
        catch (_error) {
            return { cleared: false };
        }
        if (!result.ok)
            return { cleared: false };
        await deps.refresh();
        return { cleared: true, count: result.value.deleted };
    };
}
