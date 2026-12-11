<script>
import { default as clsx } from "clsx";
import css from "../../../../../../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css";
import Fill from "./Fill.svelte";
import Row from "./Row.svelte";
import { STATUS_BLOCKS } from "./values.js";
import {createAttachmentKey as newAttachmentKey} from "svelte/attachments";
const classAttachment = newAttachmentKey();
function keepEmptyClass(node){node.setAttribute("class", "");}
function classAttributes(value){return {class: value, [classAttachment]: value === "" ? keepEmptyClass : undefined};}
function attributeValue(name,value){
  if(value == null || typeof value === "symbol" || typeof value === "function") return undefined;
  if(typeof value === "boolean" && !name.startsWith("aria-") && !name.startsWith("data-") && name!=="focusable" && name!=="draggable") return undefined;
  if(name==="src" && value==="") return undefined;
  return String(value);
}
function scalarText(value){return value == null || typeof value === "boolean" ? "" : value;}
</script>

<aside {...classAttributes(attributeValue("className", css.facts))} aria-hidden={"true"} data-forge-review-skeleton={"status"}>{#each STATUS_BLOCKS as block, index ("" + index)}<div {...classAttributes(attributeValue("className", css.statusSection))}>{#each [block.head] as guardValue_}{#if guardValue_}<div {...classAttributes(attributeValue("className", css.statusHead))}><Fill className={css.skeletonBar} width={"36px"}></Fill><Fill className={css.skeletonSummary}></Fill></div>{:else}{scalarText(guardValue_)}{/if}{/each}<div {...classAttributes(attributeValue("className", clsx(css.statusList, !block.head && css.skeletonHeadless)))}>{#each block.rows as width, row ("" + row)}<Row width={width}></Row>{/each}</div></div>{/each}</aside>
