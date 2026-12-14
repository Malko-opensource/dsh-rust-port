export {default as MarqueeText} from "./MarqueeText.svelte";
export type {MarqueeTextProps} from "./MarqueeText.svelte";
export interface HoverMarquee {
  /** Start the travel; touch pointers and text that fits do nothing. */
  readonly onPointerEnter: (event: PointerEvent) => void
  /** Return the text to its start in one step, unless the marquee is held. */
  readonly onPointerLeave: () => void
}
export interface HoverMarqueeOptions {
  /** Marquee the text while true, with or without the pointer on the row, such as while the row's menu is open. */
  readonly hold?: boolean | undefined
}
export declare function useHoverMarquee(text:{readonly current:HTMLElement|null},options?:HoverMarqueeOptions):HoverMarquee;
