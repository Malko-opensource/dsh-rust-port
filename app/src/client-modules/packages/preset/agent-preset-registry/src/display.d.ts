import type { BuiltInPresetCopyKey, PresetDisplaySource, PresetDisplayText } from "./types.display-types.js";
export declare function isBuiltInPreset(preset: PresetDisplaySource): boolean;
export declare function presetDisplayText(preset: PresetDisplaySource, t: (key: BuiltInPresetCopyKey) => string): PresetDisplayText;
