export function rowFormLabels(t, unavailable) {
    return {
        unavailable: t(unavailable), readOnly: t('settings.readOnly'), saveFailed: t('settings.saveFailed'),
        save: t('settings.save'), saving: t('settings.saving'),
    };
}
