import z from "../../../../../gateway/declarations/vendor/schemastery/src/index.js";
export declare const DEVELOPER_TOOLS_NAMESPACE = "ui-settings";
export interface DeveloperToolsSettings {
    enabled: boolean;
}
export declare const DeveloperToolsSettingsFields: {
    enabled: z<boolean, boolean, "defined">;
};
export declare const DeveloperToolsSettingsSchema: z<Schemastery.ObjectS<NoInfer<{
    enabled: z<boolean, boolean, "defined">;
}>>, Schemastery.ObjectT<NoInfer<{
    enabled: z<boolean, boolean, "defined">;
}>>, "plain">;
