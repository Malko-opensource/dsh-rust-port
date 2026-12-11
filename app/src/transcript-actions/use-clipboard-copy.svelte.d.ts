export interface ClipboardCopyState {
  /** True for one second after an accepted clipboard write. */
  readonly copied: boolean
  /** Write the current text unless a write or success indication is already active. */
  readonly onCopy: () => void
}
export declare function useClipboardCopy(text:string|(()=>string)): ClipboardCopyState;
