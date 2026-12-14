const BUILT_IN_PRESET_KEYS = {
    standard: { name: 'presetStandardName', description: 'presetStandardDescription' },
    ptc: { name: 'presetPtcName', description: 'presetPtcDescription' },
    minimal: { name: 'presetMinimalName', description: 'presetMinimalDescription' },
    cordis: { name: 'presetCordisName', description: 'presetCordisDescription' },
};
export function isBuiltInPreset(preset) {
    return preset.name === undefined && BUILT_IN_PRESET_KEYS[preset.id] !== undefined;
}
export function presetDisplayText(preset, t) {
    const keys = isBuiltInPreset(preset) ? BUILT_IN_PRESET_KEYS[preset.id] : undefined;
    if (keys !== undefined)
        return { name: t(keys.name), description: t(keys.description) };
    return {
        name: preset.name ?? preset.id,
        ...preset.description === undefined ? {} : { description: preset.description },
    };
}
