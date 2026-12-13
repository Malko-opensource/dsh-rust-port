import type { DesktopFileActions, FileActions, FileActionSource, FileSaveResult } from "../../../../../../ported/packages/client/ui-file-actions/src/types.ts";
export declare function exportName(name: string | undefined, mediaType: string): string;
export declare class BrowserFileActions implements FileActions {
    private readonly desktop;
    private downloadUrl;
    private readonly lifetime;
    readonly canSaveAs: boolean;
    constructor(desktop: DesktopFileActions | undefined);
    private read;
    save(source: FileActionSource, mode: 'download' | 'saveAs'): Promise<FileSaveResult>;
    copyImage(source: FileActionSource): Promise<void>;
    dispose(): void;
}
