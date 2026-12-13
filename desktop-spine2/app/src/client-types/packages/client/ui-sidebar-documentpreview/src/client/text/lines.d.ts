import type { DocumentTextPage } from "../../../../../../../client-modules/packages/client/ui-sidebar-documentpreview/src/client/document/contract.js";
import type { TextPage } from "../../../../../../../client-modules/packages/client/ui-sidebar-documentpreview/src/client/store.js";
export declare function linesOf(page: TextPage): string[];
export type LoadedPage = DocumentTextPage;
export declare function loadedPages(pages: Readonly<Record<number, TextPage>>): LoadedPage[];
export declare function lastLineLoaded(pages: readonly LoadedPage[]): number;
export declare function scrollToLine(body: HTMLElement, line: number): HTMLElement | undefined;
export declare function markLine(body: HTMLElement, row: HTMLElement, line: number): void;
export declare function clearLineMark(body: HTMLElement): void;
