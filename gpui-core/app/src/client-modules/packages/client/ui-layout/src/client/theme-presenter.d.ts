import type { ThemeSnapshot } from "../../../../../../client-types/packages/client/ui-theme/src/client/index.js";
export declare const DARK_ATTRIBUTE = "data-ds-dark-theme";
export declare const THEME_SOURCE_ATTRIBUTE = "data-ds-theme-source";
export declare const CONTENT_FONT_SIZE_VARIABLE = "--dsh-content-font-size";
export declare class ThemePresenter {
    private appliedTokens;
    private readonly themeColorMeta;
    private styleObserver;
    constructor();
    start(): void;
    apply(snapshot: ThemeSnapshot): void;
    private refreshThemeColor;
    dispose(): void;
}
