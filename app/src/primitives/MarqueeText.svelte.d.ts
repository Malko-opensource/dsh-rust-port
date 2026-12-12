import type {Component,Snippet} from "svelte";
import type {HTMLAttributes} from "svelte/elements";
import type {Action} from "svelte/action";
type Content=Snippet|string|number|bigint|boolean|null|undefined|Iterable<Content>|PromiseLike<Content>;
export type MarqueeTextProps=Omit<HTMLAttributes<HTMLSpanElement>,"children"> & {className?:string;children?:Content;ref?:{current:HTMLSpanElement|null}|((element:HTMLSpanElement|null)=>void|(()=>void));
  /** An action applied to the outer span: a Tooltip passes its anchor action here (attach={attach}). */
  attach?:Action<HTMLSpanElement>};
declare const component:Component<MarqueeTextProps>;
export default component;
