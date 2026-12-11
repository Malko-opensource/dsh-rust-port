import type {Component,Snippet} from "svelte";
import type {HTMLAttributes} from "svelte/elements";
type Content=Snippet|string|number|bigint|boolean|null|undefined|Iterable<Content>|PromiseLike<Content>;
export type MarqueeTextProps=Omit<HTMLAttributes<HTMLSpanElement>,"children"> & {className?:string;children?:Content;ref?:{current:HTMLSpanElement|null}|((element:HTMLSpanElement|null)=>void|(()=>void))};
declare const component:Component<MarqueeTextProps>;
export default component;
